//! Audio sessions of a device (one per app) and their mute switch.

use windows::core::{Interface, Result};
use windows::Win32::Media::Audio::{IAudioSessionControl2, IAudioSessionManager2, IMMDevice, ISimpleAudioVolume};
use windows::Win32::System::Com::CLSCTX_ALL;

pub struct Session {
    pub pid: u32,
    volume: ISimpleAudioVolume,
}

impl Session {
    pub fn set_mute(&self, mute: bool) -> bool {
        unsafe { self.volume.SetMute(mute, std::ptr::null()).is_ok() }
    }

    pub fn is_muted(&self) -> bool {
        unsafe { self.volume.GetMute().map(|b| b.as_bool()).unwrap_or(false) }
    }
}

pub fn list(dev: &IMMDevice) -> Result<Vec<Session>> {
    unsafe {
        let manager: IAudioSessionManager2 = dev.Activate(CLSCTX_ALL, None)?;
        let sessions = manager.GetSessionEnumerator()?;
        let mut out = Vec::new();
        for i in 0..sessions.GetCount()? {
            let Ok(ctl) = sessions.GetSession(i) else { continue };
            let Ok(ctl2) = ctl.cast::<IAudioSessionControl2>() else { continue };
            let Ok(volume) = ctl.cast::<ISimpleAudioVolume>() else { continue };
            out.push(Session { pid: ctl2.GetProcessId().unwrap_or(0), volume });
        }
        Ok(out)
    }
}
