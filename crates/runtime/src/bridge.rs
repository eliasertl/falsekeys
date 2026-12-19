//! Startup of the falsekeys plugin and the DLL <-> Luau bridge.
//!
//! Runs on the background thread started from `DllMain`:
//! 1. opens the log and writes the startup line (version, time, data path);
//! 2. reads `keybinds.json` from the data folder, or creates it with defaults;
//! 3. every second writes its status (`status.json` and the VISE mailbox), so
//!    the Keybinds page can tell "plugin connected" from "plugin not running".
//!
//! No game code runs here yet. Nothing blocks the game: the loop only touches
//! three small files and sleeps.

use std::fs;
use std::path::Path;
use std::time::Duration;

use falsekeys_controls::settings::Settings;
use falsekeys_controls::status::Status;

use crate::{data, log, time};

/// DLL version written to logs and the bridge.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
/// How often the status is rewritten. The page treats the plugin as gone
/// after 6 seconds without a new heartbeat.
const HEARTBEAT: Duration = Duration::from_millis(1000);

/// Runs forever on the plugin background thread.
pub fn run_forever() -> ! {
    let data_dir = data::data_dir();
    let mailbox = data::vise_mailbox_path();

    let _ = fs::create_dir_all(&data_dir);
    log::init(data_dir.join("falsekeys.log"));
    log::line(&format!(
        "falsekeys {} started at {} pid={} data={} mailbox={}",
        VERSION,
        time::stamp(),
        std::process::id(),
        data_dir.display(),
        mailbox.display()
    ));

    let settings = load_settings(&data_dir);
    log::line(&format!(
        "settings: active profile '{}' ({} profile(s)) from {}",
        settings.active_profile,
        settings.profiles.len(),
        data_dir.join("keybinds.json").display()
    ));

    let mut seq: u64 = 0;
    let mut last_error = String::new();
    loop {
        seq = seq.wrapping_add(1);
        let status = Status {
            version: VERSION.to_string(),
            profile: settings.active_profile.clone(),
            bindings: settings.bindings_field(),
            pid: std::process::id(),
            updated_unix: time::unix_now(),
            seq,
        };
        write_logged(&data_dir.join("status.json"), &status.status_json(), &mut last_error);
        write_logged(&mailbox, &status.mailbox_json(), &mut last_error);
        std::thread::sleep(HEARTBEAT);
    }
}

/// Reads `keybinds.json`, or creates it with defaults when it is missing.
/// A broken file is logged and left untouched; the plugin keeps running with
/// the in-memory defaults.
fn load_settings(data_dir: &Path) -> Settings {
    let path = data_dir.join("keybinds.json");
    match fs::read_to_string(&path) {
        Ok(text) => match Settings::from_json(&text) {
            Ok(settings) => settings,
            Err(err) => {
                log::line(&format!(
                    "settings: {} is invalid ({}); using defaults in memory, file left unchanged",
                    path.display(),
                    err
                ));
                Settings::default()
            }
        },
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
            let settings = Settings::default();
            match data::write_atomic(&path, &settings.to_json_pretty()) {
                Ok(()) => log::line(&format!("settings: created {} with defaults", path.display())),
                Err(write_err) => log::line(&format!(
                    "settings: could not create {} ({}); using defaults in memory",
                    path.display(),
                    write_err
                )),
            }
            settings
        }
        Err(err) => {
            log::line(&format!(
                "settings: cannot read {} ({}); using defaults in memory",
                path.display(),
                err
            ));
            Settings::default()
        }
    }
}

/// Writes one file atomically. Errors are logged once per distinct message,
/// so a missing folder never floods the log or stops the heartbeat.
fn write_logged(path: &Path, contents: &str, last_error: &mut String) {
    if let Err(err) = data::write_atomic(path, contents) {
        let message = format!("bridge: cannot write {} ({})", path.display(), err);
        if *last_error != message {
            log::line(&message);
            *last_error = message;
        }
    }
}
