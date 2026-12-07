//! HTTPS GET through the Windows HTTP stack (WinHTTP): system TLS, proxy settings and
//! certificate store, so no extra dependencies. Redirects are followed automatically
//! (GitHub release assets redirect to its CDN).

use std::ffi::c_void;
use windows::core::PCWSTR;
use windows::Win32::Networking::WinHttp::{
    WinHttpAddRequestHeaders, WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest, WinHttpQueryHeaders,
    WinHttpReadData, WinHttpReceiveResponse, WinHttpSendRequest, WinHttpSetTimeouts, INTERNET_DEFAULT_HTTPS_PORT,
    WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_ADDREQ_FLAG_ADD, WINHTTP_FLAG_SECURE,
};

const QUERY_STATUS_CODE: u32 = 19;
const QUERY_FLAG_NUMBER: u32 = 0x2000_0000;
const USER_AGENT: &str = "SonarDiscordFix-updater";

/// Closes a WinHTTP handle when dropped.
struct Handle(*mut c_void);

impl Drop for Handle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                let _ = WinHttpCloseHandle(self.0);
            }
        }
    }
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Splits `https://host/path?query` into `(host, "/path?query")`. Only HTTPS is accepted.
fn split(url: &str) -> Option<(&str, &str)> {
    let rest = url.strip_prefix("https://")?;
    let (host, path) = rest.split_once('/').map_or((rest, ""), |(h, p)| (h, p));
    (!host.is_empty() && !host.contains(['@', ':']))
        .then_some((host, path))
        .map(|(h, p)| (h, if p.is_empty() { "/" } else { p }))
}

/// GET `url` and return the body. Fails on non-200 responses or bodies over `limit` bytes.
pub fn get(url: &str, limit: usize) -> Result<Vec<u8>, String> {
    let (host, path) = split(url).ok_or("only https URLs are supported")?;
    let path = if path.starts_with('/') { path.to_string() } else { format!("/{path}") };
    let (host_w, path_w) = (wide(host), wide(&path));

    unsafe {
        let session = Handle(WinHttpOpen(
            PCWSTR(wide(USER_AGENT).as_ptr()),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            PCWSTR::null(),
            PCWSTR::null(),
            0,
        ));
        if session.0.is_null() {
            return Err("WinHttpOpen failed".into());
        }
        WinHttpSetTimeouts(session.0, 10_000, 10_000, 30_000, 30_000).map_err(|e| e.to_string())?;

        let connect = Handle(WinHttpConnect(session.0, PCWSTR(host_w.as_ptr()), INTERNET_DEFAULT_HTTPS_PORT, 0));
        if connect.0.is_null() {
            return Err("WinHttpConnect failed".into());
        }
        let request = Handle(WinHttpOpenRequest(
            connect.0,
            PCWSTR(wide("GET").as_ptr()),
            PCWSTR(path_w.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            std::ptr::null(),
            WINHTTP_FLAG_SECURE,
        ));
        if request.0.is_null() {
            return Err("WinHttpOpenRequest failed".into());
        }
        let accept: Vec<u16> = "Accept: application/octet-stream, text/plain, */*".encode_utf16().collect();
        let _ = WinHttpAddRequestHeaders(request.0, &accept, WINHTTP_ADDREQ_FLAG_ADD);

        WinHttpSendRequest(request.0, None, None, 0, 0, 0).map_err(|e| e.to_string())?;
        WinHttpReceiveResponse(request.0, std::ptr::null_mut()).map_err(|e| e.to_string())?;

        let mut status = 0u32;
        let mut size = std::mem::size_of::<u32>() as u32;
        WinHttpQueryHeaders(
            request.0,
            QUERY_STATUS_CODE | QUERY_FLAG_NUMBER,
            PCWSTR::null(),
            Some(&mut status as *mut u32 as *mut c_void),
            &mut size,
            std::ptr::null_mut(),
        )
        .map_err(|e| e.to_string())?;
        if status != 200 {
            return Err(format!("HTTP {status}"));
        }

        let mut body = Vec::new();
        let mut buf = vec![0u8; 64 * 1024];
        loop {
            let mut read = 0u32;
            WinHttpReadData(request.0, buf.as_mut_ptr() as *mut c_void, buf.len() as u32, &mut read)
                .map_err(|e| e.to_string())?;
            if read == 0 {
                break;
            }
            body.extend_from_slice(&buf[..read as usize]);
            if body.len() > limit {
                return Err("response too large".into());
            }
        }
        Ok(body)
    }
}

#[cfg(test)]
mod tests {
    use super::split;

    #[test]
    fn splits_https_urls() {
        assert_eq!(split("https://api.github.com/repos/a/b"), Some(("api.github.com", "repos/a/b")));
        assert_eq!(split("https://github.com"), Some(("github.com", "/")));
        assert_eq!(split("http://github.com/x"), None);
        assert_eq!(split("https://user@host/x"), None);
        assert_eq!(split("https:///x"), None);
    }
}
