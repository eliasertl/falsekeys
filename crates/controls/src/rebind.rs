//! Rebind commands from the Keybinds page to the DLL.
//!
//! The VISE Luau sandbox cannot write files. `vise.storage.set` keeps a small
//! JSON object per script under `<scripts_dir>/.data/<script_stem>.json`
//! (`%LOCALAPPDATA%\VODKA\scripts\.data\falsekeys.json` on VODKA). The page
//! saves one string under the key `rebind`: `seq|action_id|Key Name`.
//!
//! The DLL polls that file and applies a command only when `seq` is new, so
//! the same command is never applied twice (also not after a restart).

use crate::json::Json;
use crate::settings::Settings;

/// The key in the VISE storage file that holds the rebind command string.
pub const STORAGE_KEY: &str = "rebind";
/// The key in the VISE storage file that holds a reset-to-defaults command.
pub const RESET_KEY: &str = "reset";
/// The key in the VISE storage file that holds a profile command.
pub const PROFILE_KEY: &str = "profile";
/// The key in the VISE storage file that holds a mouse setting command.
pub const MOUSE_KEY: &str = "mouse";

/// A mouse setting request from the Settings tab: `seq|field|value`.
#[derive(Debug, Clone, PartialEq)]
pub struct MouseCommand {
    pub seq: u64,
    pub field: String,
    pub value: String,
}

/// Parses the VISE storage file and returns its mouse setting command, if any.
pub fn parse_mouse_storage(text: &str) -> Result<Option<MouseCommand>, String> {
    let root = Json::parse(text)?;
    let object = root.as_object().ok_or("storage root must be an object")?;
    let Some(value) = object.get(MOUSE_KEY) else {
        return Ok(None);
    };
    let command = value
        .as_str()
        .ok_or_else(|| format!("'{MOUSE_KEY}' must be a string"))?;
    if command.trim().is_empty() {
        return Ok(None);
    }
    parse_mouse_command(command).map(Some)
}

/// Parses one `seq|field|value` mouse setting command string.
pub fn parse_mouse_command(text: &str) -> Result<MouseCommand, String> {
    let mut parts = text.splitn(3, '|');
    let seq_text = parts.next().unwrap_or("").trim();
    let field = parts.next().unwrap_or("").trim();
    let value = parts.next().unwrap_or("").trim();
    if seq_text.is_empty() || field.is_empty() || value.is_empty() {
        return Err(format!("mouse command must be 'seq|field|value', got '{text}'"));
    }
    let seq: u64 = seq_text
        .parse()
        .map_err(|_| format!("bad mouse sequence number '{seq_text}'"))?;
    Ok(MouseCommand {
        seq,
        field: field.to_string(),
        value: value.to_string(),
    })
}

/// Applies a mouse setting command to the settings.
pub fn apply_mouse_command(settings: &mut Settings, command: &MouseCommand) -> Result<(), String> {
    settings.mouse.set(&command.field, &command.value)
}

/// Adds a key to an action, or removes one key from it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RebindOp {
    Add,
    Remove,
}

/// One rebind request from the Keybinds page.
#[derive(Debug, Clone, PartialEq)]
pub struct Rebind {
    pub seq: u64,
    pub action: String,
    pub key: String,
    pub op: RebindOp,
}

/// Parses the VISE storage file and returns its rebind command, if any.
/// `Ok(None)` means the file has no command yet.
pub fn parse_storage(text: &str) -> Result<Option<Rebind>, String> {
    let root = Json::parse(text)?;
    let object = root.as_object().ok_or("storage root must be an object")?;
    let Some(value) = object.get(STORAGE_KEY) else {
        return Ok(None);
    };
    let command = value
        .as_str()
        .ok_or_else(|| format!("'{STORAGE_KEY}' must be a string"))?;
    if command.trim().is_empty() {
        return Ok(None);
    }
    parse_command(command).map(Some)
}

/// One reset request from the Keybinds page: `seq|action_id[,action_id...]`
/// or `seq|*` for every action in the table.
#[derive(Debug, Clone, PartialEq)]
pub struct Reset {
    pub seq: u64,
    /// Action ids to reset; empty means every action in the table.
    pub actions: Vec<String>,
}

/// Parses the VISE storage file and returns its reset command, if any.
/// `Ok(None)` means the file has no reset command yet.
pub fn parse_reset_storage(text: &str) -> Result<Option<Reset>, String> {
    let root = Json::parse(text)?;
    let object = root.as_object().ok_or("storage root must be an object")?;
    let Some(value) = object.get(RESET_KEY) else {
        return Ok(None);
    };
    let command = value
        .as_str()
        .ok_or_else(|| format!("'{RESET_KEY}' must be a string"))?;
    if command.trim().is_empty() {
        return Ok(None);
    }
    parse_reset_command(command).map(Some)
}

/// Parses one `seq|action_id[,action_id...]` or `seq|*` command string.
pub fn parse_reset_command(text: &str) -> Result<Reset, String> {
    let (seq_text, target) = text
        .split_once('|')
        .ok_or_else(|| format!("reset command must be 'seq|action ids', got '{text}'"))?;
    let seq_text = seq_text.trim();
    let target = target.trim();
    if seq_text.is_empty() || target.is_empty() {
        return Err(format!("reset command must be 'seq|action ids', got '{text}'"));
    }
    let seq: u64 = seq_text
        .parse()
        .map_err(|_| format!("bad reset sequence number '{seq_text}'"))?;
    let actions = if target == "*" {
        Vec::new()
    } else {
        let mut actions = Vec::new();
        for id in target.split(',') {
            let id = id.trim();
            if id.is_empty() {
                return Err(format!("empty action id in reset command '{text}'"));
            }
            actions.push(id.to_string());
        }
        actions
    };
    Ok(Reset { seq, actions })
}

/// A profile request from the Keybinds page: `seq|switch|Name`,
/// `seq|new|Name`, `seq|delete|Name` or `seq|rename|NewName` (renames the
/// active profile).
#[derive(Debug, Clone, PartialEq)]
pub struct ProfileCommand {
    pub seq: u64,
    pub action: ProfileAction,
    pub name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProfileAction {
    Switch,
    New,
    Delete,
    Rename,
}

/// Parses the VISE storage file and returns its profile command, if any.
pub fn parse_profile_storage(text: &str) -> Result<Option<ProfileCommand>, String> {
    let root = Json::parse(text)?;
    let object = root.as_object().ok_or("storage root must be an object")?;
    let Some(value) = object.get(PROFILE_KEY) else {
        return Ok(None);
    };
    let command = value
        .as_str()
        .ok_or_else(|| format!("'{PROFILE_KEY}' must be a string"))?;
    if command.trim().is_empty() {
        return Ok(None);
    }
    parse_profile_command(command).map(Some)
}

/// Parses one `seq|switch|Name` or `seq|new|Name` command string.
pub fn parse_profile_command(text: &str) -> Result<ProfileCommand, String> {
    let mut parts = text.splitn(3, '|');
    let seq_text = parts.next().unwrap_or("").trim();
    let kind = parts.next().unwrap_or("").trim();
    let name = parts.next().unwrap_or("").trim();
    if seq_text.is_empty() || kind.is_empty() || name.is_empty() {
        return Err(format!("profile command must be 'seq|kind|name', got '{text}'"));
    }
    let seq: u64 = seq_text
        .parse()
        .map_err(|_| format!("bad profile sequence number '{seq_text}'"))?;
    let action = match kind {
        "switch" => ProfileAction::Switch,
        "new" => ProfileAction::New,
        "delete" => ProfileAction::Delete,
        "rename" => ProfileAction::Rename,
        other => return Err(format!("unknown profile command '{other}'")),
    };
    Ok(ProfileCommand { seq, action, name: name.to_string() })
}

/// Applies a profile command to the settings.
pub fn apply_profile_command(settings: &mut Settings, command: &ProfileCommand) -> Result<(), String> {
    match command.action {
        ProfileAction::Switch => settings.switch_profile(&command.name),
        ProfileAction::New => settings.create_profile(&command.name),
        ProfileAction::Delete => settings.delete_profile(&command.name),
        ProfileAction::Rename => {
            let old = settings.active_profile.clone();
            settings.rename_profile(&old, &command.name)
        }
    }
}

/// Parses one `seq|action_id|add|Key Name` or `seq|action_id|remove|Key Name`
/// command string. The older 3-part `seq|action_id|Key Name` form is accepted
/// as `add`.
pub fn parse_command(text: &str) -> Result<Rebind, String> {
    let mut parts = text.splitn(4, '|');
    let seq_text = parts.next().unwrap_or("").trim();
    let action = parts.next().unwrap_or("").trim();
    let third = parts.next().unwrap_or("").trim();
    let fourth = parts.next().map(str::trim);
    let (op, key) = match fourth {
        Some(key) => {
            let op = match third {
                "add" => RebindOp::Add,
                "remove" => RebindOp::Remove,
                other => {
                    return Err(format!(
                        "unknown rebind operation '{other}' (expected 'add' or 'remove')"
                    ))
                }
            };
            (op, key)
        }
        None => (RebindOp::Add, third),
    };
    if seq_text.is_empty() || action.is_empty() || key.is_empty() {
        return Err(format!(
            "rebind command must be 'seq|action|op|key', got '{text}'"
        ));
    }
    let seq: u64 = seq_text
        .parse()
        .map_err(|_| format!("bad rebind sequence number '{seq_text}'"))?;
    Ok(Rebind {
        seq,
        action: action.to_string(),
        key: key.to_string(),
        op,
    })
}

/// Restores the default keys of the named actions in the active profile, or
/// of every action in the action table when `actions` is empty. Returns how
/// many actions were reset.
pub fn apply_reset(settings: &mut Settings, actions: &[String]) -> Result<usize, String> {
    let targets: Vec<String> = if actions.is_empty() {
        crate::actions::ACTIONS.iter().map(|a| a.id.to_string()).collect()
    } else {
        for id in actions {
            if crate::actions::by_id(id).is_none() {
                return Err(format!("unknown action id '{id}'"));
            }
        }
        actions.to_vec()
    };
    let profile_name = settings.active_profile.clone();
    let profile = settings
        .profiles
        .get_mut(&profile_name)
        .ok_or_else(|| format!("active profile '{profile_name}' is missing"))?;
    for id in &targets {
        let action = crate::actions::by_id(id).ok_or_else(|| format!("unknown action id '{id}'"))?;
        let keys: Vec<String> = action.default_keys.iter().map(|k| k.to_string()).collect();
        profile.insert(id.clone(), keys);
    }
    Ok(targets.len())
}

/// Adds a key to one action in the active profile, or removes it. An action
/// can hold several keys; adding a key that is already there does nothing,
/// and removing a key that is not there does nothing.
pub fn apply_rebind(
    settings: &mut Settings,
    action: &str,
    key: &str,
    op: RebindOp,
) -> Result<(), String> {
    if action.is_empty() {
        return Err("rebind action id is empty".to_string());
    }
    if key.is_empty() {
        return Err("rebind key is empty".to_string());
    }
    let profile_name = settings.active_profile.clone();
    let profile = settings
        .profiles
        .get_mut(&profile_name)
        .ok_or_else(|| format!("active profile '{profile_name}' is missing"))?;
    match op {
        RebindOp::Add => {
            let keys = profile.entry(action.to_string()).or_default();
            if !keys.iter().any(|k| k == key) {
                keys.push(key.to_string());
            }
        }
        RebindOp::Remove => {
            if let Some(keys) = profile.get_mut(action) {
                keys.retain(|k| k != key);
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_storage_with_command() {
        let text = r#"{"rebind":"7|move_left|J"}"#;
        let rebind = parse_storage(text).expect("must parse").expect("has command");
        assert_eq!(
            rebind,
            Rebind {
                seq: 7,
                action: "move_left".to_string(),
                key: "J".to_string(),
                op: RebindOp::Add,
            }
        );
    }

    #[test]
    fn parses_storage_without_command() {
        assert_eq!(parse_storage("{}").expect("empty object"), None);
        assert_eq!(parse_storage(r#"{"rebind":""}"#).expect("empty string"), None);
        assert!(parse_storage("not json").is_err());
        assert!(parse_storage(r#"{"rebind":5}"#).is_err());
    }

    #[test]
    fn rejects_bad_command_strings() {
        assert!(parse_command("").is_err());
        assert!(parse_command("7|move_left").is_err());
        assert!(parse_command("x|move_left|J").is_err());
        assert!(parse_command("7||J").is_err());
        assert!(parse_command("7|move_left|").is_err());
        assert!(parse_command("7|move_left|toggle|J").is_err());
        assert!(parse_command("7|move_left|add|").is_err());
        assert_eq!(
            parse_command("8|attack|add|R").expect("add form"),
            Rebind {
                seq: 8,
                action: "attack".to_string(),
                key: "R".to_string(),
                op: RebindOp::Add,
            }
        );
        assert_eq!(
            parse_command("9|attack|remove|Left Click").expect("remove form"),
            Rebind {
                seq: 9,
                action: "attack".to_string(),
                key: "Left Click".to_string(),
                op: RebindOp::Remove,
            }
        );
    }

    #[test]
    fn key_names_with_spaces_and_symbols_survive() {
        let rebind = parse_command("12|attack|Left Click").expect("must parse");
        assert_eq!(rebind.key, "Left Click");
        let rebind = parse_command("13|menu_left|Left Arrow").expect("must parse");
        assert_eq!(rebind.key, "Left Arrow");
    }

    #[test]
    fn applies_rebind_to_active_profile_only() {
        let mut settings = Settings::default();
        settings.profiles.insert(
            "Profile 2".to_string(),
            [("move_left".to_string(), vec!["K".to_string()])].into_iter().collect(),
        );
        apply_rebind(&mut settings, "move_left", "J", RebindOp::Add).expect("must apply");
        assert_eq!(
            settings.profiles["Profile 1"]["move_left"],
            vec!["A".to_string(), "J".to_string()]
        );
        assert_eq!(settings.profiles["Profile 2"]["move_left"], vec!["K".to_string()]);
        let text = settings.to_json_pretty();
        let again = Settings::from_json(&text).expect("must round-trip");
        assert_eq!(
            again.profiles["Profile 1"]["move_left"],
            vec!["A".to_string(), "J".to_string()]
        );
    }

    #[test]
    fn adds_and_removes_multiple_keys_on_an_action() {
        let mut settings = Settings::default();
        // Attack starts as Left Click; add R, then remove Left Click.
        apply_rebind(&mut settings, "attack", "R", RebindOp::Add).expect("add");
        assert_eq!(
            settings.profiles["Profile 1"]["attack"],
            vec!["Left Click".to_string(), "R".to_string()]
        );
        // Adding the same key again does not duplicate it.
        apply_rebind(&mut settings, "attack", "R", RebindOp::Add).expect("add again");
        assert_eq!(settings.profiles["Profile 1"]["attack"].len(), 2);
        apply_rebind(&mut settings, "attack", "Left Click", RebindOp::Remove).expect("remove");
        assert_eq!(settings.profiles["Profile 1"]["attack"], vec!["R".to_string()]);
        // Removing a key that is not bound does nothing; the list can go empty.
        apply_rebind(&mut settings, "attack", "Z", RebindOp::Remove).expect("remove missing");
        apply_rebind(&mut settings, "attack", "R", RebindOp::Remove).expect("remove last");
        assert!(settings.profiles["Profile 1"]["attack"].is_empty());
        assert!(!settings
            .bindings_field()
            .split(';')
            .any(|entry| entry.starts_with("attack=")));
        assert!(settings.bindings_field().contains("jump=Space"));
    }

    #[test]
    fn parses_reset_storage_and_commands() {
        let text = r#"{"rebind":"7|move_left|J","reset":"8|move_left"}"#;
        let reset = parse_reset_storage(text).expect("must parse").expect("has command");
        assert_eq!(reset, Reset { seq: 8, actions: vec!["move_left".to_string()] });
        assert_eq!(parse_reset_storage("{}").expect("empty object"), None);
        assert_eq!(
            parse_reset_command("9|move_left,move_right").expect("list"),
            Reset { seq: 9, actions: vec!["move_left".to_string(), "move_right".to_string()] }
        );
        assert_eq!(parse_reset_command("10|*").expect("all"), Reset { seq: 10, actions: vec![] });
        assert!(parse_reset_command("").is_err());
        assert!(parse_reset_command("x|move_left").is_err());
        assert!(parse_reset_command("11|").is_err());
        assert!(parse_reset_command("11|move_left,").is_err());
    }

    #[test]
    fn resets_row_group_and_all_in_active_profile() {
        let mut settings = Settings::default();
        apply_rebind(&mut settings, "move_left", "A", RebindOp::Remove).expect("must apply");
        apply_rebind(&mut settings, "move_left", "J", RebindOp::Add).expect("must apply");
        apply_rebind(&mut settings, "move_right", "K", RebindOp::Add).expect("must apply");
        apply_reset(&mut settings, &["move_left".to_string()]).expect("row reset");
        assert_eq!(settings.profiles["Profile 1"]["move_left"], vec!["A".to_string()]);
        assert_eq!(
            settings.profiles["Profile 1"]["move_right"],
            vec!["D".to_string(), "K".to_string()]
        );
        apply_reset(&mut settings, &["move_left".to_string(), "move_right".to_string()])
            .expect("group reset");
        assert_eq!(settings.profiles["Profile 1"]["move_right"], vec!["D".to_string()]);
        apply_rebind(&mut settings, "jump", "J", RebindOp::Add).expect("must apply");
        let count = apply_reset(&mut settings, &[]).expect("all reset");
        assert_eq!(count, crate::actions::ACTIONS.len());
        assert_eq!(settings.profiles["Profile 1"]["jump"], vec!["Space".to_string()]);
        assert!(apply_reset(&mut settings, &["no_such_action".to_string()]).is_err());
    }

    #[test]
    fn parses_mouse_storage_and_commands() {
        let text = r#"{"mouse":"5|sensitivity|1.5"}"#;
        let command = parse_mouse_storage(text).expect("must parse").expect("has command");
        assert_eq!(
            command,
            MouseCommand {
                seq: 5,
                field: "sensitivity".to_string(),
                value: "1.5".to_string(),
            }
        );
        assert_eq!(parse_mouse_storage("{}").expect("empty object"), None);
        assert_eq!(parse_mouse_storage(r#"{"mouse":""}"#).expect("empty string"), None);
        assert!(parse_mouse_storage(r#"{"mouse":5}"#).is_err());
        assert!(parse_mouse_command("").is_err());
        assert!(parse_mouse_command("x|invertY|1").is_err());
        assert!(parse_mouse_command("6|invertY").is_err());
        assert!(parse_mouse_command("6||1").is_err());
        let mut settings = Settings::default();
        apply_mouse_command(&mut settings, &command).expect("must apply");
        assert_eq!(settings.mouse.sensitivity, 1.5);
        let bad = MouseCommand {
            seq: 6,
            field: "sensitivity".to_string(),
            value: "99".to_string(),
        };
        assert!(apply_mouse_command(&mut settings, &bad).is_err());
        assert_eq!(settings.mouse.sensitivity, 1.5);
    }

    #[test]
    fn parses_profile_storage_and_commands() {
        let text = r#"{"profile":"9|switch|Profile 2"}"#;
        let command = parse_profile_storage(text).expect("must parse").expect("has command");
        assert_eq!(
            command,
            ProfileCommand { seq: 9, action: ProfileAction::Switch, name: "Profile 2".to_string() }
        );
        assert_eq!(parse_profile_storage("{}").expect("empty object"), None);
        assert_eq!(
            parse_profile_command("10|new|Profile 3").expect("new"),
            ProfileCommand { seq: 10, action: ProfileAction::New, name: "Profile 3".to_string() }
        );
        assert!(parse_profile_command("").is_err());
        assert!(parse_profile_command("x|switch|Profile 2").is_err());
        assert!(parse_profile_command("11|copy|Profile 2").is_err());
        assert!(parse_profile_command("11|switch|").is_err());
    }

    #[test]
    fn switches_and_creates_profiles_with_own_bindings() {
        let mut settings = Settings::default();
        apply_rebind(&mut settings, "move_left", "J", RebindOp::Add).expect("must apply");
        let new_profile = ProfileCommand {
            seq: 1,
            action: ProfileAction::New,
            name: "Profile 2".to_string(),
        };
        apply_profile_command(&mut settings, &new_profile).expect("new profile");
        assert_eq!(settings.active_profile, "Profile 2");
        assert_eq!(settings.profile_names(), vec!["Profile 1".to_string(), "Profile 2".to_string()]);
        assert_eq!(
            settings.profiles["Profile 2"]["move_left"],
            vec!["A".to_string(), "J".to_string()]
        );
        apply_rebind(&mut settings, "move_left", "K", RebindOp::Add).expect("must apply");
        assert_eq!(
            settings.profiles["Profile 2"]["move_left"],
            vec!["A".to_string(), "J".to_string(), "K".to_string()]
        );
        assert_eq!(
            settings.profiles["Profile 1"]["move_left"],
            vec!["A".to_string(), "J".to_string()]
        );
        let switch_back = ProfileCommand {
            seq: 2,
            action: ProfileAction::Switch,
            name: "Profile 1".to_string(),
        };
        apply_profile_command(&mut settings, &switch_back).expect("switch back");
        assert_eq!(settings.active_profile, "Profile 1");
        assert!(settings.bindings_field().contains("move_left=A|J"));
        let missing = ProfileCommand {
            seq: 3,
            action: ProfileAction::Switch,
            name: "Nope".to_string(),
        };
        assert!(apply_profile_command(&mut settings, &missing).is_err());
        let duplicate = ProfileCommand {
            seq: 4,
            action: ProfileAction::New,
            name: "Profile 2".to_string(),
        };
        assert!(apply_profile_command(&mut settings, &duplicate).is_err());
        let text = settings.to_json_pretty();
        let again = Settings::from_json(&text).expect("must round-trip");
        assert_eq!(again, settings);
    }

    #[test]
    fn renames_and_deletes_profiles() {
        let mut settings = Settings::default();
        let new_profile = ProfileCommand {
            seq: 1,
            action: ProfileAction::New,
            name: "Profile 2".to_string(),
        };
        apply_profile_command(&mut settings, &new_profile).expect("new profile");
        apply_rebind(&mut settings, "move_left", "J", RebindOp::Add).expect("must apply");
        let rename = ProfileCommand {
            seq: 2,
            action: ProfileAction::Rename,
            name: "Street".to_string(),
        };
        apply_profile_command(&mut settings, &rename).expect("rename active");
        assert_eq!(settings.active_profile, "Street");
        assert_eq!(settings.profile_names(), vec!["Profile 1".to_string(), "Street".to_string()]);
        assert_eq!(
            settings.profiles["Street"]["move_left"],
            vec!["A".to_string(), "J".to_string()]
        );
        let duplicate = ProfileCommand {
            seq: 3,
            action: ProfileAction::Rename,
            name: "Profile 1".to_string(),
        };
        assert!(apply_profile_command(&mut settings, &duplicate).is_err());
        let delete_active = ProfileCommand {
            seq: 4,
            action: ProfileAction::Delete,
            name: "Street".to_string(),
        };
        apply_profile_command(&mut settings, &delete_active).expect("delete active");
        assert_eq!(settings.active_profile, "Profile 1");
        assert_eq!(settings.profile_names(), vec!["Profile 1".to_string()]);
        let delete_last = ProfileCommand {
            seq: 5,
            action: ProfileAction::Delete,
            name: "Profile 1".to_string(),
        };
        assert!(apply_profile_command(&mut settings, &delete_last).is_err());
        assert_eq!(settings.profiles.len(), 1);
        let text = settings.to_json_pretty();
        let again = Settings::from_json(&text).expect("must round-trip");
        assert_eq!(again, settings);
    }

    #[test]
    fn applies_rebind_to_new_action_id() {
        let mut settings = Settings::default();
        apply_rebind(&mut settings, "my_extra", "F6", RebindOp::Add).expect("must apply");
        assert_eq!(settings.profiles["Profile 1"]["my_extra"], vec!["F6".to_string()]);
    }
}
