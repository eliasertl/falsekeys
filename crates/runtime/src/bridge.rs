//! Startup of the falsekeys plugin and the DLL <-> Luau bridge.
//!
//! Runs on the background thread started from `DllMain`:
//! 1. opens the log and writes the startup line (version, time, data path);
//! 2. reads `keybinds.json` from the data folder, or creates it with defaults;
//! 3. every second writes its status (`status.json` and the VISE mailbox), so
//!    the Keybinds page can tell "plugin connected" from "plugin not running";
//! 4. every 250 ms reads VISE's per-script storage file for a rebind command
//!    from the page, applies it, writes `keybinds.json`, reloads that file and
//!    publishes the new status at once.
//!
//! No game code runs here yet. Nothing blocks the game: the loop only touches
//! small files and sleeps.

use std::fs;
use std::path::Path;
use std::time::Duration;

use falsekeys_controls::rebind::{self, Rebind};
use falsekeys_controls::settings::Settings;
use falsekeys_controls::status::Status;

use crate::{data, log, time};

/// DLL version written to logs and the bridge.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
/// How often the rebind command file is read. Every 4th tick (1 second) the
/// status is rewritten; the page treats the plugin as gone after 6 seconds
/// without a new heartbeat.
const POLL: Duration = Duration::from_millis(250);
const HEARTBEAT_TICKS: u32 = 4;

/// Runs forever on the plugin background thread.
pub fn run_forever() -> ! {
    let data_dir = data::data_dir();
    let mailbox = data::vise_mailbox_path();
    let storage = data::vise_storage_path();
    let settings_path = data_dir.join("keybinds.json");

    let _ = fs::create_dir_all(&data_dir);
    log::init(data_dir.join("falsekeys.log"));
    log::line(&format!(
        "falsekeys {} started at {} pid={} data={} mailbox={} storage={}",
        VERSION,
        time::stamp(),
        std::process::id(),
        data_dir.display(),
        mailbox.display(),
        storage.display()
    ));

    let mut settings = load_settings(&data_dir);
    log::line(&format!(
        "settings: active profile '{}' ({} profile(s)) from {}",
        settings.active_profile,
        settings.profiles.len(),
        settings_path.display()
    ));

    // A command left in VISE's storage from an earlier session must not be
    // applied again: start after its sequence number.
    let mut last_rebind_seq = current_rebind_seq(&storage);
    let mut seq: u64 = 0;
    let mut ticks: u32 = 0;
    let mut last_error = String::new();
    loop {
        let mut changed = false;
        if poll_rebind(
            &storage,
            &settings_path,
            &mut last_rebind_seq,
            &mut settings,
            &mut last_error,
        ) {
            changed = true;
        }
        if changed || ticks % HEARTBEAT_TICKS == 0 {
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
        }
        ticks = ticks.wrapping_add(1);
        std::thread::sleep(POLL);
    }
}

/// Reads the rebind command file. Applies one new command and returns `true`
/// when a rebind took effect, so the caller publishes the status at once.
fn poll_rebind(
    storage: &Path,
    settings_path: &Path,
    last_seq: &mut u64,
    settings: &mut Settings,
    last_error: &mut String,
) -> bool {
    let text = match fs::read_to_string(storage) {
        Ok(text) => text,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return false,
        Err(err) => {
            log_once(
                &format!("screen: cannot read {} ({})", storage.display(), err),
                last_error,
            );
            return false;
        }
    };
    let command = match rebind::parse_storage(&text) {
        Ok(Some(command)) => command,
        Ok(None) => return false,
        Err(err) => {
            log_once(
                &format!("screen: bad command in {} ({})", storage.display(), err),
                last_error,
            );
            return false;
        }
    };
    if command.seq <= *last_seq {
        return false;
    }
    *last_seq = command.seq;
    let before = settings.clone();
    if let Err(err) = rebind::apply_rebind(settings, &command.action, &command.key) {
        log::line(&format!("screen: rebind {} -> {} ignored ({})", command.action, command.key, err));
        return false;
    }
    match save_and_reload(settings, settings_path) {
        Ok(reloaded) => {
            *settings = reloaded;
            log::line(&format!(
                "settings: rebind {} -> {} in '{}' (from screen, seq {})",
                command.action,
                command.key,
                settings.active_profile,
                command.seq
            ));
            true
        }
        Err(err) => {
            *settings = before;
            log::line(&format!(
                "settings: rebind {} -> {} not saved ({}); using the previous settings",
                command.action, command.key, err
            ));
            false
        }
    }
}

/// Writes `keybinds.json`, then reads it back and parses it. The copy from
/// the file becomes the live settings, so the file is the single source.
fn save_and_reload(settings: &Settings, settings_path: &Path) -> Result<Settings, String> {
    data::write_atomic(settings_path, &settings.to_json_pretty())
        .map_err(|err| format!("cannot write keybinds.json ({err})"))?;
    let text = fs::read_to_string(settings_path)
        .map_err(|err| format!("cannot read keybinds.json back ({err})"))?;
    Settings::from_json(&text).map_err(|err| format!("keybinds.json is invalid after write ({err})"))
}

/// The sequence number of the command already in the storage file, or 0.
fn current_rebind_seq(storage: &Path) -> u64 {
    let Ok(text) = fs::read_to_string(storage) else {
        return 0;
    };
    match rebind::parse_storage(&text) {
        Ok(Some(Rebind { seq, .. })) => seq,
        _ => 0,
    }
}

/// Logs a message only when it differs from the last one, so a broken file
/// never floods the log every 250 ms.
fn log_once(message: &str, last_error: &mut String) {
    if *last_error != message {
        log::line(message);
        *last_error = message.to_string();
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
