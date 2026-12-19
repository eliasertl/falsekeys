//! File paths and safe file writes for the falsekeys plugin data folder.
//!
//! Plugin data folder: `%LOCALAPPDATA%\falsekeys`
//!   - `keybinds.json`: settings (owned by this DLL)
//!   - `status.json`: last written plugin status
//!   - `falsekeys.log`: plugin log
//!
//! Bridge mailbox read by VISE's Luau runtime:
//!   `%LOCALAPPDATA%\VISE\custom_menu_cmd.json`

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

/// `%LOCALAPPDATA%` (or the temp folder if the variable is missing).
pub fn local_app_data() -> PathBuf {
    match std::env::var_os("LOCALAPPDATA") {
        Some(value) if !value.is_empty() => PathBuf::from(value),
        _ => std::env::temp_dir(),
    }
}

/// The falsekeys plugin data folder.
pub fn data_dir() -> PathBuf {
    local_app_data().join("falsekeys")
}

/// The VISE command mailbox the Keybinds page polls through `vise.menu.poll_cmd()`.
pub fn vise_mailbox_path() -> PathBuf {
    local_app_data().join("VISE").join("custom_menu_cmd.json")
}

/// VISE's per-script storage file for `falsekeys.luau`. The page writes its
/// rebind command here; the DLL polls it.
pub fn vise_storage_path() -> PathBuf {
    local_app_data()
        .join("VODKA")
        .join("scripts")
        .join(".data")
        .join("falsekeys.json")
}

/// Writes `contents` to `path` through a temp file and rename, so readers
/// never see a half-written file. Creates missing parent folders.
pub fn write_atomic(path: &Path, contents: &str) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("file");
    let tmp = path.with_file_name(format!("{file_name}.tmp{}", std::process::id()));
    let write_result = (|| -> std::io::Result<()> {
        let mut file = fs::File::create(&tmp)?;
        file.write_all(contents.as_bytes())?;
        file.flush()?;
        let _ = file.sync_all();
        Ok(())
    })();
    if let Err(err) = write_result {
        let _ = fs::remove_file(&tmp);
        return Err(err);
    }
    if let Err(err) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(err);
    }
    Ok(())
}
