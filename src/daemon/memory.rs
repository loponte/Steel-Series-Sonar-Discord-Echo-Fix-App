//! Keeps the idle service small: periodically hands unused pages back to Windows.

use std::time::Duration;
use windows::Win32::System::Threading::{GetCurrentProcess, SetProcessWorkingSetSize};

const EVERY: Duration = Duration::from_secs(20);

pub fn keep_trimmed() {
    std::thread::spawn(|| loop {
        unsafe {
            // (SIZE_T)-1 for both limits = "empty the working set".
            let _ = SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);
        }
        std::thread::sleep(EVERY);
    });
}
