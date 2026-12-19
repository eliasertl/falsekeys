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

/// One rebind request from the Keybinds page.
#[derive(Debug, Clone, PartialEq)]
pub struct Rebind {
    pub seq: u64,
    pub action: String,
    pub key: String,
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

/// Parses one `seq|action_id|Key Name` command string.
pub fn parse_command(text: &str) -> Result<Rebind, String> {
    let mut parts = text.splitn(3, '|');
    let seq_text = parts.next().unwrap_or("").trim();
    let action = parts.next().unwrap_or("").trim();
    let key = parts.next().unwrap_or("").trim();
    if seq_text.is_empty() || action.is_empty() || key.is_empty() {
        return Err(format!("rebind command must be 'seq|action|key', got '{text}'"));
    }
    let seq: u64 = seq_text
        .parse()
        .map_err(|_| format!("bad rebind sequence number '{seq_text}'"))?;
    Ok(Rebind {
        seq,
        action: action.to_string(),
        key: key.to_string(),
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

/// Replaces the keys of one action in the active profile with a single key.
pub fn apply_rebind(settings: &mut Settings, action: &str, key: &str) -> Result<(), String> {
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
    profile.insert(action.to_string(), vec![key.to_string()]);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_storage_with_command() {
        let text = r#"{"rebind":"7|move_left|J"}"#;
        let rebind = parse_storage(text).expect("must parse").expect("has command");
        assert_eq!(rebind, Rebind { seq: 7, action: "move_left".to_string(), key: "J".to_string() });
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
        apply_rebind(&mut settings, "move_left", "J").expect("must apply");
        assert_eq!(settings.profiles["Profile 1"]["move_left"], vec!["J".to_string()]);
        assert_eq!(settings.profiles["Profile 2"]["move_left"], vec!["K".to_string()]);
        let text = settings.to_json_pretty();
        let again = Settings::from_json(&text).expect("must round-trip");
        assert_eq!(again.profiles["Profile 1"]["move_left"], vec!["J".to_string()]);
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
        apply_rebind(&mut settings, "move_left", "J").expect("must apply");
        apply_rebind(&mut settings, "move_right", "K").expect("must apply");
        apply_reset(&mut settings, &["move_left".to_string()]).expect("row reset");
        assert_eq!(settings.profiles["Profile 1"]["move_left"], vec!["A".to_string()]);
        assert_eq!(settings.profiles["Profile 1"]["move_right"], vec!["K".to_string()]);
        apply_reset(&mut settings, &["move_left".to_string(), "move_right".to_string()])
            .expect("group reset");
        assert_eq!(settings.profiles["Profile 1"]["move_right"], vec!["D".to_string()]);
        apply_rebind(&mut settings, "jump", "J").expect("must apply");
        let count = apply_reset(&mut settings, &[]).expect("all reset");
        assert_eq!(count, crate::actions::ACTIONS.len());
        assert_eq!(settings.profiles["Profile 1"]["jump"], vec!["Space".to_string()]);
        assert!(apply_reset(&mut settings, &["no_such_action".to_string()]).is_err());
    }

    #[test]
    fn applies_rebind_to_new_action_id() {
        let mut settings = Settings::default();
        apply_rebind(&mut settings, "my_extra", "F6").expect("must apply");
        assert_eq!(settings.profiles["Profile 1"]["my_extra"], vec!["F6".to_string()]);
    }
}
