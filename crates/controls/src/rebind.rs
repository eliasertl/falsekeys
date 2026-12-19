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

/// The key in the VISE storage file that holds the command string.
pub const STORAGE_KEY: &str = "rebind";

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
    fn applies_rebind_to_new_action_id() {
        let mut settings = Settings::default();
        apply_rebind(&mut settings, "my_extra", "F6").expect("must apply");
        assert_eq!(settings.profiles["Profile 1"]["my_extra"], vec!["F6".to_string()]);
    }
}
