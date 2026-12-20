//! falsekeys-runtime: the falsekeys Windows DLL.
//!
//! VODKA loads `.dll` and `.asi` files from its `mods` folder before the game
//! starts. On load this DLL starts one background thread and returns at once;
//! the thread writes the startup log line, loads or creates `keybinds.json`
//! and serves the status bridge to the VISE Keybinds page.
//!
//! Skeleton only: no input handling, no game hooks. falsekeys is licensed
//! GPL-3.0-only; see the repository LICENSE and NOTICE files. Nothing in this
//! crate is copied from truekeys yet.

#![cfg(windows)]

mod bridge;
mod camera;
mod data;
mod game;
mod glyphs;
mod hooks;
mod input;
mod log;
mod map;
mod menu;
mod native;
mod time;
mod win;

use core::ffi::c_void;
use core::sync::atomic::{AtomicBool, Ordering};

type Dword = u32;
type Bool = i32;
type Handle = *mut c_void;

#[link(name = "kernel32")]
extern "system" {
    fn CreateThread(
        thread_attributes: *mut c_void,
        stack_size: usize,
        start_address: Option<unsafe extern "system" fn(*mut c_void) -> Dword>,
        parameter: *mut c_void,
        creation_flags: Dword,
        thread_id: *mut Dword,
    ) -> Handle;
    fn DisableThreadLibraryCalls(module: *mut c_void) -> Bool;
    fn CloseHandle(handle: Handle) -> Bool;
}

const DLL_PROCESS_ATTACH: Dword = 1;
static STARTED: AtomicBool = AtomicBool::new(false);

/// DLL entry point called by the Windows loader (and by VODKA's mod loader).
///
/// Only starts the background thread here: no file, log or environment work
/// runs inside the loader lock.
#[no_mangle]
pub extern "system" fn DllMain(module: *mut c_void, reason: Dword, _reserved: *mut c_void) -> Bool {
    if reason == DLL_PROCESS_ATTACH {
        // SAFETY: plain Win32 calls with valid null defaults; the thread entry
        // only uses the process heap and files opened after the load returns.
        unsafe {
            DisableThreadLibraryCalls(module);
            if STARTED
                .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
                .is_ok()
            {
                let thread = CreateThread(
                    core::ptr::null_mut(),
                    0,
                    Some(thread_main),
                    core::ptr::null_mut(),
                    0,
                    core::ptr::null_mut(),
                );
                if !thread.is_null() {
                    CloseHandle(thread);
                }
            }
        }
    }
    // TRUE for every other reason.
    1
}

unsafe extern "system" fn thread_main(_parameter: *mut c_void) -> Dword {
    // Never panics back into the loader: run_forever only uses checked calls.
    bridge::run_forever();
}

#[cfg(test)]
mod tests {
    use super::time;

    #[test]
    fn stamps_are_iso_utc() {
        let stamp = time::stamp();
        assert!(stamp.ends_with('Z'), "stamp must end with Z: {stamp}");
        assert_eq!(stamp.len(), 20, "stamp must be YYYY-MM-DDTHH:MM:SSZ: {stamp}");
        assert_eq!(time::stamp_from_unix(1_800_000_000), "2027-01-15T08:00:00Z");
    }
}
