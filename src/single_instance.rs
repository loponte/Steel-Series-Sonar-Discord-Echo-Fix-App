//! Named-mutex guard so each process role (daemon, UI) runs only once.

use windows::core::PCWSTR;
use windows::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS, HANDLE};
use windows::Win32::System::Threading::CreateMutexW;

/// Keeps the mutex alive for the process lifetime.
pub struct Guard(#[allow(dead_code)] HANDLE);

/// `Some(guard)` if we are the first holder of `name`, `None` if another process already is.
pub fn acquire(name: &str) -> Option<Guard> {
    let wide: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        let handle = CreateMutexW(None, true, PCWSTR(wide.as_ptr())).ok()?;
        if GetLastError() == ERROR_ALREADY_EXISTS {
            return None;
        }
        Some(Guard(handle))
    }
}
