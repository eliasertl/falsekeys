//! Turns the active profile of `keybinds.json` into a flat list of bindings:
//! each key code with the game action names and values it drives.
//!
//! The DLL resolves the names to the game's action table and reads the keys
//! once per game frame (see `game_actions` for the action mapping).

use crate::actions::{self, ACTIONS};
use crate::game_actions;
use crate::keymap;
use crate::settings::Settings;

/// One bound key: its input code and the game actions it sends.
#[derive(Debug, Clone, PartialEq)]
pub struct KeyBinding {
    pub code: u16,
    pub action_id: &'static str,
    pub key_name: String,
    pub targets: Vec<(&'static str, f32)>,
}

/// Builds the bindings of the active profile. Returns the bindings and notes
/// for the log (unknown key names, action ids with no game action yet).
pub fn compile(settings: &Settings) -> (Vec<KeyBinding>, Vec<String>) {
    let mut out = Vec::new();
    let mut notes = Vec::new();
    let mut unmapped: Vec<&str> = Vec::new();
    let Some(profile) = settings.profiles.get(&settings.active_profile) else {
        notes.push(format!("input: active profile '{}' is missing", settings.active_profile));
        return (out, notes);
    };
    for action in ACTIONS {
        // The Settings shortcut opens the Keybinds page; it is not a game action.
        if action.id == actions::OPEN_KEYBINDS_ID {
            continue;
        }
        let Some(keys) = profile.get(action.id) else {
            continue;
        };
        let mut mapped_any = false;
        for key_name in keys {
            let Some(code) = keymap::key_code(key_name) else {
                notes.push(format!(
                    "input: unknown key '{}' for {} ignored",
                    key_name, action.id
                ));
                continue;
            };
            let targets = game_actions::targets(action.id, key_name);
            if targets.is_empty() {
                continue;
            }
            mapped_any = true;
            out.push(KeyBinding {
                code,
                action_id: action.id,
                key_name: key_name.clone(),
                targets: targets.to_vec(),
            });
        }
        if !mapped_any && unmapped.len() < 16 {
            unmapped.push(action.id);
        }
    }
    if !unmapped.is_empty() {
        notes.push(format!(
            "input: no game action mapping yet for {} (left out for now)",
            unmapped.join(", ")
        ));
    }
    (out, notes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_profile_compiles_core_bindings() {
        let settings = Settings::default();
        let (bindings, _notes) = compile(&settings);
        let find = |action: &str| {
            bindings
                .iter()
                .find(|b| b.action_id == action)
                .unwrap_or_else(|| panic!("missing binding for {action}"))
        };
        let left = find("move_left");
        assert_eq!(left.code, 0x41);
        assert!(left.targets.iter().any(|&(n, v)| n == "MOVE_LR" && v == -1.0));
        let attack = find("attack");
        assert_eq!(attack.code, 0x01);
        assert!(attack.targets.iter().any(|&(n, _)| n == "ATTACK"));
        let wheel = find("weapon_next");
        assert_eq!(wheel.code, keymap::WHEEL_DOWN);
        assert!(!bindings.iter().any(|b| b.action_id == actions::OPEN_KEYBINDS_ID));
    }

    #[test]
    fn rebinding_changes_the_compiled_key() {
        let mut settings = Settings::default();
        settings.profiles.get_mut("Profile 1").unwrap().insert(
            "move_left".to_string(),
            vec!["J".to_string()],
        );
        let (bindings, _) = compile(&settings);
        let left = bindings.iter().find(|b| b.action_id == "move_left").unwrap();
        assert_eq!(left.code, 0x4A);
    }

    #[test]
    fn unknown_key_names_are_reported_not_fatal() {
        let mut settings = Settings::default();
        settings.profiles.get_mut("Profile 1").unwrap().insert(
            "move_left".to_string(),
            vec!["Not A Key".to_string()],
        );
        let (bindings, notes) = compile(&settings);
        assert!(!bindings.iter().any(|b| b.action_id == "move_left"));
        assert!(notes.iter().any(|n| n.contains("Not A Key")));
    }
}
