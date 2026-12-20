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

use falsekeys_controls::rebind::{self, MouseCommand, ProfileCommand, Rebind, Reset};
use falsekeys_controls::settings::Settings;
use falsekeys_controls::status::Status;
use falsekeys_controls::vodka as vodka_cfg;

use crate::{data, input, log, time};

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

    check_vodka();
    input::sync_settings(&settings);
    input::try_start();

    // Commands left in VISE's storage from an earlier session must not be
    // applied again: start after their sequence numbers.
    let mut last_rebind_seq = current_rebind_seq(&storage);
    let mut last_reset_seq = current_reset_seq(&storage);
    let mut last_profile_seq = current_profile_seq(&storage);
    let mut last_mouse_seq = current_mouse_seq(&storage);
    let mut seq: u64 = 0;
    let mut ticks: u32 = 0;
    let mut last_error = String::new();
    loop {
        let changed = poll_commands(
            &storage,
            &settings_path,
            &mut last_rebind_seq,
            &mut last_reset_seq,
            &mut last_profile_seq,
            &mut last_mouse_seq,
            &mut settings,
            &mut last_error,
        );
        if changed {
            input::sync_settings(&settings);
        }
        if ticks % HEARTBEAT_TICKS == 0 {
            input::try_start();
        }
        if changed || ticks % HEARTBEAT_TICKS == 0 {
            seq = seq.wrapping_add(1);
            let status = Status {
                version: VERSION.to_string(),
                profile: settings.active_profile.clone(),
                profiles: settings.profile_names().join("|"),
                bindings: settings.bindings_field(),
                mouse: settings.mouse.field(),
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

/// Switches VODKA's own keyboard mode off when the launcher's bindings file
/// still has it on. VODKA reads the file before the game starts, so a change
/// takes effect after one restart; the log says so.
fn check_vodka() {
    if std::env::var("LARP_MNK")
        .ok()
        .is_some_and(|v| vodka_cfg::flag(&v) == Some(false))
    {
        log::line("vodka: its own keyboard mode is off (LARP_MNK=0)");
        return;
    }
    let Some(path) = std::env::var_os("LARP_MNK_BINDINGS") else {
        log::line("vodka: no LARP_MNK_BINDINGS (not started by VODKA's launcher): keyboard mode not checked");
        return;
    };
    let path = std::path::PathBuf::from(path);
    let text = fs::read_to_string(&path).unwrap_or_default();
    let (found, new) = vodka_cfg::check_text(&text);
    match found {
        vodka_cfg::Found::Off => {
            log::line(&format!("vodka: its own keyboard mode is off ({})", path.display()));
        }
        vodka_cfg::Found::SwitchedOff => {
            let new = new.unwrap_or_default();
            match data::write_atomic(&path, &new) {
                Ok(()) => log::line(&format!(
                    "vodka: its own keyboard mode was on; switched off in {} (Enabled = 0): restart the game once for it to apply",
                    path.display()
                )),
                Err(err) => log::line(&format!(
                    "vodka: its own keyboard mode is on and {} could not be written ({err}): put Enabled = 0 in it by hand",
                    path.display()
                )),
            }
        }
        _ => {
            log::line("vodka: its own keyboard mode is on");
        }
    }
}

/// One command from the Keybinds page.
enum ScreenCommand {
    Rebind(Rebind),
    Reset(Reset),
    Profile(ProfileCommand),
    Mouse(MouseCommand),
}

impl ScreenCommand {
    fn seq(&self) -> u64 {
        match self {
            ScreenCommand::Rebind(c) => c.seq,
            ScreenCommand::Reset(c) => c.seq,
            ScreenCommand::Profile(c) => c.seq,
            ScreenCommand::Mouse(c) => c.seq,
        }
    }
}

/// Reads the VISE storage file and applies every new rebind or reset command
/// in sequence order. Returns `true` when at least one command took effect,
/// so the caller publishes the status at once.
fn poll_commands(
    storage: &Path,
    settings_path: &Path,
    last_rebind_seq: &mut u64,
    last_reset_seq: &mut u64,
    last_profile_seq: &mut u64,
    last_mouse_seq: &mut u64,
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
    let mut pending: Vec<ScreenCommand> = Vec::new();
    match rebind::parse_storage(&text) {
        Ok(Some(command)) if command.seq > *last_rebind_seq => {
            *last_rebind_seq = command.seq;
            pending.push(ScreenCommand::Rebind(command));
        }
        Ok(_) => {}
        Err(err) => log_once(
            &format!("screen: bad rebind command in {} ({})", storage.display(), err),
            last_error,
        ),
    }
    match rebind::parse_reset_storage(&text) {
        Ok(Some(command)) if command.seq > *last_reset_seq => {
            *last_reset_seq = command.seq;
            pending.push(ScreenCommand::Reset(command));
        }
        Ok(_) => {}
        Err(err) => log_once(
            &format!("screen: bad reset command in {} ({})", storage.display(), err),
            last_error,
        ),
    }
    match rebind::parse_profile_storage(&text) {
        Ok(Some(command)) if command.seq > *last_profile_seq => {
            *last_profile_seq = command.seq;
            pending.push(ScreenCommand::Profile(command));
        }
        Ok(_) => {}
        Err(err) => log_once(
            &format!("screen: bad profile command in {} ({})", storage.display(), err),
            last_error,
        ),
    }
    match rebind::parse_mouse_storage(&text) {
        Ok(Some(command)) if command.seq > *last_mouse_seq => {
            *last_mouse_seq = command.seq;
            pending.push(ScreenCommand::Mouse(command));
        }
        Ok(_) => {}
        Err(err) => log_once(
            &format!("screen: bad mouse command in {} ({})", storage.display(), err),
            last_error,
        ),
    }
    pending.sort_by_key(ScreenCommand::seq);
    let mut changed = false;
    for command in pending {
        match command {
            ScreenCommand::Rebind(command) => {
                let verb = match command.op {
                    rebind::RebindOp::Add => "add",
                    rebind::RebindOp::Remove => "remove",
                };
                let label = format!("rebind {} {} {}", command.action, verb, command.key);
                if apply_command(settings, settings_path, &label, command.seq, |s| {
                    rebind::apply_rebind(s, &command.action, &command.key, command.op)
                }) {
                    changed = true;
                }
            }
            ScreenCommand::Reset(command) => {
                let target = if command.actions.is_empty() {
                    "all".to_string()
                } else {
                    command.actions.join(",")
                };
                let label = format!("reset {target} to defaults");
                if apply_command(settings, settings_path, &label, command.seq, |s| {
                    rebind::apply_reset(s, &command.actions).map(|_| ()).map_err(|err| err)
                }) {
                    changed = true;
                }
            }
            ScreenCommand::Profile(command) => {
                let label = match command.action {
                    rebind::ProfileAction::Switch => format!("profile switch to '{}'", command.name),
                    rebind::ProfileAction::New => format!("profile new '{}'", command.name),
                    rebind::ProfileAction::Delete => format!("profile delete '{}'", command.name),
                    rebind::ProfileAction::Rename => format!("profile rename to '{}'", command.name),
                };
                if apply_command(settings, settings_path, &label, command.seq, |s| {
                    rebind::apply_profile_command(s, &command)
                }) {
                    changed = true;
                }
            }
            ScreenCommand::Mouse(command) => {
                let label = format!("mouse {} = {}", command.field, command.value);
                if apply_command(settings, settings_path, &label, command.seq, |s| {
                    rebind::apply_mouse_command(s, &command)
                }) {
                    changed = true;
                }
            }
        }
    }
    changed
}

/// Applies one command, saves `keybinds.json` and logs the result. On a save
/// error the previous settings are restored.
fn apply_command<F>(
    settings: &mut Settings,
    settings_path: &Path,
    label: &str,
    seq: u64,
    apply: F,
) -> bool
where
    F: FnOnce(&mut Settings) -> Result<(), String>,
{
    let before = settings.clone();
    if let Err(err) = apply(settings) {
        log::line(&format!("screen: {label} ignored ({err})"));
        return false;
    }
    match save_and_reload(settings, settings_path) {
        Ok(reloaded) => {
            *settings = reloaded;
            log::line(&format!(
                "settings: {label} in '{}' (from screen, seq {seq})",
                settings.active_profile
            ));
            true
        }
        Err(err) => {
            *settings = before;
            log::line(&format!(
                "settings: {label} not saved ({err}); using the previous settings"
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

/// The rebind sequence number already in the storage file, or 0.
fn current_rebind_seq(storage: &Path) -> u64 {
    let Ok(text) = fs::read_to_string(storage) else {
        return 0;
    };
    match rebind::parse_storage(&text) {
        Ok(Some(Rebind { seq, .. })) => seq,
        _ => 0,
    }
}

/// The profile sequence number already in the storage file, or 0.
fn current_profile_seq(storage: &Path) -> u64 {
    let Ok(text) = fs::read_to_string(storage) else {
        return 0;
    };
    match rebind::parse_profile_storage(&text) {
        Ok(Some(ProfileCommand { seq, .. })) => seq,
        _ => 0,
    }
}

/// The mouse setting sequence number already in the storage file, or 0.
fn current_mouse_seq(storage: &Path) -> u64 {
    let Ok(text) = fs::read_to_string(storage) else {
        return 0;
    };
    match rebind::parse_mouse_storage(&text) {
        Ok(Some(MouseCommand { seq, .. })) => seq,
        _ => 0,
    }
}

/// The reset sequence number already in the storage file, or 0.
fn current_reset_seq(storage: &Path) -> u64 {
    let Ok(text) = fs::read_to_string(storage) else {
        return 0;
    };
    match rebind::parse_reset_storage(&text) {
        Ok(Some(Reset { seq, .. })) => seq,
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
            Ok(mut settings) => {
                let added = settings.add_missing_defaults();
                if added > 0 {
                    match data::write_atomic(&path, &settings.to_json_pretty()) {
                        Ok(()) => log::line(&format!(
                            "settings: added default keys for {added} new action(s) in {}",
                            path.display()
                        )),
                        Err(err) => log::line(&format!(
                            "settings: could not save default keys for {added} new action(s) in {} ({err})",
                            path.display()
                        )),
                    }
                }
                settings
            }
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
