//! Self-update from GitHub Releases: look up the latest release, download the installer,
//! verify its SHA-256 against the release's `SHA256SUMS.txt`, then run it silently.
//! Only assets of this repository's releases are accepted (see [`release::TRUSTED_PREFIX`]).

mod http;
mod release;
mod sha256;
mod version;

use crate::config::data_dir;
use crate::events::{EventLog, Sink};
use release::Release;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use version::Version;

const MAX_JSON: usize = 1024 * 1024;
const MAX_INSTALLER: usize = 64 * 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Stage {
    /// A newer version exists.
    Available,
    Downloading,
    /// Downloaded and verified; ready to run.
    Ready,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Status {
    pub version: String,
    pub stage: Stage,
}

/// What the window shows about updates.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateInfo {
    pub status: Option<Status>,
    pub checking: bool,
    /// Outcome of the last manual/automatic check: `"uptodate"` or `"error"`.
    pub last_result: Option<String>,
}

#[derive(Default)]
struct Inner {
    info: UpdateInfo,
    release: Option<Release>,
    installer: Option<PathBuf>,
}

pub struct Updater {
    inner: Mutex<Inner>,
    busy: AtomicBool,
    log: Arc<EventLog>,
}

impl Updater {
    pub fn new(log: Arc<EventLog>) -> Self {
        Self { inner: Mutex::new(Inner::default()), busy: AtomicBool::new(false), log }
    }

    pub fn info(&self) -> UpdateInfo {
        self.inner.lock().unwrap().info.clone()
    }

    pub fn is_ready(&self) -> bool {
        self.inner.lock().unwrap().installer.is_some()
    }

    /// Runs `f` unless another update operation is in progress.
    fn exclusive<T>(&self, f: impl FnOnce() -> T) -> Option<T> {
        self.busy.compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire).ok()?;
        let out = f();
        self.busy.store(false, Ordering::Release);
        Some(out)
    }

    fn set(&self, f: impl FnOnce(&mut Inner)) {
        f(&mut self.inner.lock().unwrap());
    }

    /// Looks for a newer release and downloads it (verified) if there is one.
    pub fn refresh(&self) {
        if self.check() {
            self.download();
        }
    }

    /// Looks for a newer release. Returns `true` if one is available.
    pub fn check(&self) -> bool {
        self.exclusive(|| self.check_inner()).unwrap_or(false)
    }

    fn check_inner(&self) -> bool {
        self.set(|i| i.info.checking = true);
        let result = http::get(&release::sums_url(), MAX_JSON).and_then(|body| {
            release::parse_sums(&String::from_utf8_lossy(&body))
                .ok_or_else(|| "no installable release found".to_string())
        });
        match result {
            Ok(rel) if rel.version > Version::current() => {
                let version = rel.version.to_string();
                let first_time = self.inner.lock().unwrap().release.as_ref().map(|r| r.version) != Some(rel.version);
                self.set(|i| {
                    if i.release.as_ref().map(|r| r.version) != Some(rel.version) {
                        i.installer = None; // a newer release than the one we had downloaded
                    }
                    let stage = if i.installer.is_some() { Stage::Ready } else { Stage::Available };
                    i.info = UpdateInfo {
                        status: Some(Status { version: version.clone(), stage }),
                        checking: false,
                        last_result: None,
                    };
                    i.release = Some(rel);
                });
                if first_time {
                    self.log.emit("log_upd_available", &[("v", version)]);
                }
                true
            }
            Ok(_) => {
                self.set(|i| {
                    i.info = UpdateInfo { status: None, checking: false, last_result: Some("uptodate".into()) }
                });
                false
            }
            Err(e) => {
                self.set(|i| {
                    i.info.checking = false;
                    i.info.last_result = Some("error".into());
                });
                self.log.emit("log_upd_error", &[("msg", e)]);
                false
            }
        }
    }

    /// Downloads and verifies the installer of the release found by [`Self::check`].
    /// Returns `true` if it is ready to run.
    pub fn download(&self) -> bool {
        self.exclusive(|| self.download_inner()).unwrap_or(false)
    }

    fn download_inner(&self) -> bool {
        let Some(rel) = self.inner.lock().unwrap().release.clone() else { return false };
        if self.is_ready() {
            return true;
        }
        let version = rel.version.to_string();
        self.set(|i| i.info.status = Some(Status { version: version.clone(), stage: Stage::Downloading }));

        let outcome = (|| -> Result<PathBuf, String> {
            let data = http::get(&release::installer_url(&rel), MAX_INSTALLER)?;
            if sha256::sha256_hex(&data) != rel.sha256 {
                return Err("the downloaded installer does not match its SHA-256".into());
            }
            let dir = data_dir().join("update");
            std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
            let path = dir.join(&rel.installer_name);
            std::fs::write(&path, data).map_err(|e| e.to_string())?;
            Ok(path)
        })();

        match outcome {
            Ok(path) => {
                self.set(|i| {
                    i.installer = Some(path);
                    i.info.status = Some(Status { version: version.clone(), stage: Stage::Ready });
                });
                self.log.emit("log_upd_ready", &[("v", version)]);
                true
            }
            Err(e) => {
                self.set(|i| i.info.status = Some(Status { version, stage: Stage::Available }));
                self.log.emit("log_upd_error", &[("msg", e)]);
                false
            }
        }
    }

    /// Runs the downloaded installer silently; it replaces the app and starts it again.
    /// Returns `true` if the installer was launched (the caller should then quit).
    pub fn apply(&self) -> bool {
        let (path, version) = {
            let inner = self.inner.lock().unwrap();
            match (&inner.installer, &inner.info.status) {
                (Some(p), Some(s)) => (p.clone(), s.version.clone()),
                _ => return false,
            }
        };
        self.log.emit("log_upd_installing", &[("v", version)]);
        std::process::Command::new(path)
            .args(["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/UPDATE=1"])
            .spawn()
            .is_ok()
    }
}
