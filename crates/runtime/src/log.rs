//! The falsekeys log file (`%LOCALAPPDATA%\falsekeys\falsekeys.log`).
//!
//! Every open/write error is ignored: logging must never take the game down.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

static LOG_PATH: OnceLock<PathBuf> = OnceLock::new();
static LOG_LOCK: Mutex<()> = Mutex::new(());

/// Sets the log file path (called once from the background thread).
pub fn init(path: PathBuf) {
    let _ = OpenOptions::new().create(true).append(true).open(&path);
    let _ = LOG_PATH.set(path);
}

/// Appends one timestamped line to the log file. Safe to call from any thread.
pub fn line(message: &str) {
    let Some(path) = LOG_PATH.get() else {
        return;
    };
    let Ok(_guard) = LOG_LOCK.lock() else {
        return;
    };
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(file, "{} {}", crate::time::stamp(), message);
    }
}
