//! The falsekeys settings file (`keybinds.json`), schema version 1.
//!
//! Shape:
//!
//! ```json
//! {
//!   "version": 1,
//!   "activeProfile": "Profile 1",
//!   "mouse": {
//!     "sensitivity": 1,
//!     "aimSensitivity": 0.7,
//!     "verticalSensitivity": 1,
//!     "invertY": false,
//!     "menuHover": true
//!   },
//!   "profiles": {
//!     "Profile 1": {
//!       "move_left": ["A"]
//!     }
//!   }
//! }
//! ```
//!
//! The DLL owns reading and writing this file. The Keybinds screen edits it
//! through the bridge in later steps. The default profile holds the default
//! keys of every action in [`crate::actions`].

use std::collections::BTreeMap;

use crate::actions::{self, ACTIONS};
use crate::json::{quote, Json};

/// Profile names must be non-empty and must not contain the bridge separators.
fn validate_profile_name(name: &str) -> Result<(), String> {
    if name.trim().is_empty() {
        return Err("profile name is empty".to_string());
    }
    if name.contains('|') || name.contains(';') {
        return Err(format!("profile name '{name}' contains '|' or ';'"));
    }
    Ok(())
}

pub const SCHEMA_VERSION: u32 = 1;
pub const DEFAULT_PROFILE: &str = "Profile 1";
/// Allowed range of the mouse sensitivity values.
pub const MOUSE_SENSITIVITY_MIN: f32 = 0.05;
pub const MOUSE_SENSITIVITY_MAX: f32 = 10.0;

/// The optional `"mouse"` object: mouse look and menu hover settings. A
/// settings file without it uses these defaults.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MouseSettings {
    /// Mouse look speed (`1` is the stock speed).
    pub sensitivity: f32,
    /// Mouse look speed while aiming (share of `sensitivity`).
    pub aim_sensitivity: f32,
    /// Up and down look speed (share of `sensitivity`).
    pub vertical_sensitivity: f32,
    /// Move the camera up when the mouse moves up.
    pub invert_y: bool,
    /// The menu item under the pointer gets the focus.
    pub menu_hover: bool,
}

impl Default for MouseSettings {
    fn default() -> Self {
        MouseSettings {
            sensitivity: 1.0,
            aim_sensitivity: 0.7,
            vertical_sensitivity: 1.0,
            invert_y: false,
            menu_hover: true,
        }
    }
}

fn mouse_number_in_range(name: &str, value: f64) -> Result<f32, String> {
    if value.is_finite()
        && value >= f64::from(MOUSE_SENSITIVITY_MIN)
        && value <= f64::from(MOUSE_SENSITIVITY_MAX)
    {
        Ok(value as f32)
    } else {
        Err(format!(
            "'mouse.{name}' must be between {MOUSE_SENSITIVITY_MIN} and {MOUSE_SENSITIVITY_MAX}, got {value}"
        ))
    }
}

/// A number without needless zeros: `1.0` -> `"1"`, `0.7` -> `"0.7"`. Rust's
/// shortest float text keeps every value that came from the file or a command.
fn number_text(value: f32) -> String {
    format!("{value}")
}

impl MouseSettings {
    /// Parses the `"mouse"` object. Missing fields keep their default; a bad
    /// value is an error.
    fn from_object(object: &BTreeMap<String, Json>) -> Result<MouseSettings, String> {
        let mut mouse = MouseSettings::default();
        for (key, value) in object {
            match key.as_str() {
                "sensitivity" | "aimSensitivity" | "verticalSensitivity" => {
                    let number = value
                        .as_f64()
                        .ok_or_else(|| format!("'mouse.{key}' must be a number"))?;
                    let number = mouse_number_in_range(key, number)?;
                    match key.as_str() {
                        "sensitivity" => mouse.sensitivity = number,
                        "aimSensitivity" => mouse.aim_sensitivity = number,
                        _ => mouse.vertical_sensitivity = number,
                    }
                }
                "invertY" | "menuHover" => {
                    let Json::Bool(flag) = value else {
                        return Err(format!("'mouse.{key}' must be true or false"));
                    };
                    if key == "invertY" {
                        mouse.invert_y = *flag;
                    } else {
                        mouse.menu_hover = *flag;
                    }
                }
                other => return Err(format!("unknown mouse setting '{other}'")),
            }
        }
        Ok(mouse)
    }

    /// One flat bridge string for the status payload:
    /// `sensitivity=1;aimSensitivity=0.7;verticalSensitivity=1;invertY=0;menuHover=1`.
    pub fn field(&self) -> String {
        format!(
            "sensitivity={};aimSensitivity={};verticalSensitivity={};invertY={};menuHover={}",
            number_text(self.sensitivity),
            number_text(self.aim_sensitivity),
            number_text(self.vertical_sensitivity),
            u8::from(self.invert_y),
            u8::from(self.menu_hover),
        )
    }

    /// Sets one field from a bridge command (`seq|field|value`).
    pub fn set(&mut self, field: &str, value: &str) -> Result<(), String> {
        let value = value.trim();
        let parse_number = |name: &str| -> Result<f32, String> {
            let number: f64 = value
                .parse()
                .map_err(|_| format!("bad number '{value}' for mouse.{name}"))?;
            mouse_number_in_range(name, number)
        };
        let parse_flag = |name: &str| -> Result<bool, String> {
            match value {
                "1" | "true" => Ok(true),
                "0" | "false" => Ok(false),
                other => Err(format!(
                    "bad value '{other}' for mouse.{name} (expected true or false)"
                )),
            }
        };
        match field {
            "sensitivity" => self.sensitivity = parse_number(field)?,
            "aimSensitivity" => self.aim_sensitivity = parse_number(field)?,
            "verticalSensitivity" => self.vertical_sensitivity = parse_number(field)?,
            "invertY" => self.invert_y = parse_flag(field)?,
            "menuHover" => self.menu_hover = parse_flag(field)?,
            other => return Err(format!("unknown mouse setting '{other}'")),
        }
        Ok(())
    }
}

/// One profile: action id -> list of key names.
pub type Profile = BTreeMap<String, Vec<String>>;

/// The whole settings file.
#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    pub version: u32,
    pub active_profile: String,
    pub mouse: MouseSettings,
    pub profiles: BTreeMap<String, Profile>,
}

impl Default for Settings {
    fn default() -> Self {
        let mut profile = Profile::new();
        for action in ACTIONS {
            let keys: Vec<String> = action.default_keys.iter().map(|k| k.to_string()).collect();
            profile.insert(action.id.to_string(), keys);
        }
        let mut profiles = BTreeMap::new();
        profiles.insert(DEFAULT_PROFILE.to_string(), profile);
        Settings {
            version: SCHEMA_VERSION,
            active_profile: DEFAULT_PROFILE.to_string(),
            mouse: MouseSettings::default(),
            profiles,
        }
    }
}

impl Settings {
    /// The names of all profiles, in file order.
    pub fn profile_names(&self) -> Vec<String> {
        self.profiles.keys().cloned().collect()
    }

    /// Makes an existing profile the active one.
    pub fn switch_profile(&mut self, name: &str) -> Result<(), String> {
        if !self.profiles.contains_key(name) {
            return Err(format!("profile '{name}' does not exist"));
        }
        self.active_profile = name.to_string();
        Ok(())
    }

    /// Creates a new profile as a copy of the active profile and makes it the
    /// active one.
    pub fn create_profile(&mut self, name: &str) -> Result<(), String> {
        validate_profile_name(name)?;
        if self.profiles.contains_key(name) {
            return Err(format!("profile '{name}' already exists"));
        }
        let active = self.profiles.get(&self.active_profile).cloned().unwrap_or_default();
        self.profiles.insert(name.to_string(), active);
        self.active_profile = name.to_string();
        Ok(())
    }

    /// Deletes a profile. The last profile cannot be deleted. Deleting the
    /// active profile makes the first remaining profile active.
    pub fn delete_profile(&mut self, name: &str) -> Result<(), String> {
        if !self.profiles.contains_key(name) {
            return Err(format!("profile '{name}' does not exist"));
        }
        if self.profiles.len() <= 1 {
            return Err("cannot delete the last profile".to_string());
        }
        self.profiles.remove(name);
        if self.active_profile == name {
            self.active_profile = self.profile_names().into_iter().next().unwrap_or_default();
        }
        Ok(())
    }

    /// Renames a profile and keeps its bindings. The active profile name
    /// follows the rename.
    pub fn rename_profile(&mut self, old: &str, new: &str) -> Result<(), String> {
        if !self.profiles.contains_key(old) {
            return Err(format!("profile '{old}' does not exist"));
        }
        validate_profile_name(new)?;
        if old == new {
            return Ok(());
        }
        if self.profiles.contains_key(new) {
            return Err(format!("profile '{new}' already exists"));
        }
        let bindings = self.profiles.remove(old).unwrap_or_default();
        self.profiles.insert(new.to_string(), bindings);
        if self.active_profile == old {
            self.active_profile = new.to_string();
        }
        Ok(())
    }

    /// The active profile's bindings as one flat bridge string:
    /// `action_id=Key1|Key2;other_id=Key`, in action table order. Only actions
    /// with at least one key are listed. The Keybinds page parses this.
    pub fn bindings_field(&self) -> String {
        let Some(profile) = self.profiles.get(&self.active_profile) else {
            return String::new();
        };
        let mut parts = Vec::new();
        for action in ACTIONS {
            if let Some(keys) = profile.get(action.id) {
                if !keys.is_empty() {
                    parts.push(format!("{}={}", action.id, keys.join("|")));
                }
            }
        }
        // Profile entries that are not in the action table stay visible too.
        for (id, keys) in profile {
            if !keys.is_empty() && actions::by_id(id).is_none() {
                parts.push(format!("{id}={}", keys.join("|")));
            }
        }
        parts.join(";")
    }

    /// Parses and validates a settings file. Returns a reason on bad input.
    pub fn from_json(text: &str) -> Result<Settings, String> {
        let root = Json::parse(text)?;
        let root = root.as_object().ok_or("settings root must be an object")?;

        let version_value = root.get("version").ok_or("missing 'version'")?;
        let version_number = version_value.as_f64().ok_or("'version' must be a number")?;
        if version_number != SCHEMA_VERSION as f64 {
            return Err(format!("unsupported settings version {version_number} (expected {SCHEMA_VERSION})"));
        }

        let active_profile = root
            .get("activeProfile")
            .and_then(Json::as_str)
            .ok_or("missing or non-string 'activeProfile'")?
            .to_string();
        if active_profile.is_empty() {
            return Err("'activeProfile' must not be empty".to_string());
        }

        let profiles_obj = root
            .get("profiles")
            .and_then(Json::as_object)
            .ok_or("missing or non-object 'profiles'")?;
        let mut profiles: BTreeMap<String, Profile> = BTreeMap::new();
        for (profile_name, profile_value) in profiles_obj {
            let actions = profile_value
                .as_object()
                .ok_or_else(|| format!("profile '{profile_name}' must be an object"))?;
            let mut profile = Profile::new();
            for (action_id, keys_value) in actions {
                let keys = keys_value
                    .as_array()
                    .ok_or_else(|| format!("action '{action_id}' in '{profile_name}' must be an array of key names"))?;
                let mut key_names = Vec::with_capacity(keys.len());
                for key in keys {
                    let name = key
                        .as_str()
                        .ok_or_else(|| format!("action '{action_id}' in '{profile_name}' has a non-string key name"))?;
                    key_names.push(name.to_string());
                }
                profile.insert(action_id.clone(), key_names);
            }
            profiles.insert(profile_name.clone(), profile);
        }

        if !profiles.contains_key(&active_profile) {
            return Err(format!("activeProfile '{active_profile}' is not in 'profiles'"));
        }

        let mouse = match root.get("mouse") {
            None => MouseSettings::default(),
            Some(value) => {
                let object = value.as_object().ok_or("'mouse' must be an object")?;
                MouseSettings::from_object(object)?
            }
        };

        Ok(Settings { version: SCHEMA_VERSION, active_profile, mouse, profiles })
    }

    /// Adds the default keys of actions that are not in a profile yet, for
    /// settings files written before a new action was added. Existing action
    /// entries (including cleared ones) are kept. Returns how many entries
    /// were added.
    pub fn add_missing_defaults(&mut self) -> usize {
        let mut added = 0;
        for profile in self.profiles.values_mut() {
            for action in ACTIONS {
                if !profile.contains_key(action.id) {
                    let keys: Vec<String> = action.default_keys.iter().map(|k| k.to_string()).collect();
                    profile.insert(action.id.to_string(), keys);
                    added += 1;
                }
            }
        }
        added
    }

    /// Writes the settings in the documented, readable shape.
    pub fn to_json_pretty(&self) -> String {
        let mut out = String::new();
        out.push_str("{\n");
        out.push_str(&format!("  \"version\": {},\n", self.version));
        out.push_str(&format!("  \"activeProfile\": {},\n", quote(&self.active_profile)));
        out.push_str("  \"mouse\": {\n");
        out.push_str(&format!(
            "    \"sensitivity\": {},\n",
            number_text(self.mouse.sensitivity)
        ));
        out.push_str(&format!(
            "    \"aimSensitivity\": {},\n",
            number_text(self.mouse.aim_sensitivity)
        ));
        out.push_str(&format!(
            "    \"verticalSensitivity\": {},\n",
            number_text(self.mouse.vertical_sensitivity)
        ));
        out.push_str(&format!("    \"invertY\": {},\n", self.mouse.invert_y));
        out.push_str(&format!("    \"menuHover\": {}\n", self.mouse.menu_hover));
        out.push_str("  },\n");
        out.push_str("  \"profiles\": {");
        if self.profiles.is_empty() {
            out.push_str("}\n}\n");
            return out;
        }
        out.push('\n');
        let profile_count = self.profiles.len();
        for (p_index, (profile_name, profile)) in self.profiles.iter().enumerate() {
            out.push_str(&format!("    {}: {{", quote(profile_name)));
            if profile.is_empty() {
                out.push('}');
            } else {
                out.push('\n');
                let action_count = profile.len();
                for (a_index, (action_id, keys)) in profile.iter().enumerate() {
                    let keys_text: Vec<String> = keys.iter().map(|k| quote(k)).collect();
                    out.push_str(&format!("      {}: [{}]", quote(action_id), keys_text.join(", ")));
                    if a_index + 1 < action_count {
                        out.push(',');
                    }
                    out.push('\n');
                }
                out.push_str("    }");
            }
            if p_index + 1 < profile_count {
                out.push(',');
            }
            out.push('\n');
        }
        out.push_str("  }\n}\n");
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_round_trips() {
        let settings = Settings::default();
        let text = settings.to_json_pretty();
        let parsed = Settings::from_json(&text).expect("default JSON must parse");
        assert_eq!(parsed, settings);
        assert_eq!(parsed.active_profile, "Profile 1");
        assert_eq!(parsed.profiles["Profile 1"]["move_left"], vec!["A".to_string()]);
    }

    #[test]
    fn defaults_cover_every_action() {
        let settings = Settings::default();
        let profile = &settings.profiles["Profile 1"];
        for action in ACTIONS {
            assert!(profile.contains_key(action.id), "missing default for {}", action.id);
        }
        assert_eq!(profile.len(), ACTIONS.len());
    }

    #[test]
    fn bindings_field_lists_bound_actions() {
        let settings = Settings::default();
        let field = settings.bindings_field();
        assert!(field.contains("move_left=A"), "field: {field}");
        assert!(field.contains("attack=Left Click"), "field: {field}");
        assert!(field.contains("bike_lean=Num 8|Num 5"), "field: {field}");
        assert!(!field.contains(";;"), "empty entries in field: {field}");
        assert_eq!(field.matches('=').count(), ACTIONS.len());
    }

    #[test]
    fn bindings_field_skips_empty_and_keeps_unknown_ids() {
        let mut settings = Settings::default();
        let profile = settings.profiles.get_mut("Profile 1").unwrap();
        profile.insert("jump".to_string(), vec![]);
        profile.insert("my_extra".to_string(), vec!["J".to_string()]);
        let field = settings.bindings_field();
        assert!(!field.contains(";jump=") && !field.starts_with("jump="), "field: {field}");
        assert!(field.ends_with("my_extra=J"), "field: {field}");
    }

    #[test]
    fn adds_defaults_for_missing_actions_only() {
        let mut settings = Settings::from_json(
            r#"{"version":1,"activeProfile":"Profile 1","profiles":{"Profile 1":{"move_left":[]}}}"#,
        )
        .expect("must parse");
        let before = settings.profiles["Profile 1"].len();
        let added = settings.add_missing_defaults();
        assert_eq!(added, ACTIONS.len() - before);
        assert_eq!(settings.profiles["Profile 1"]["move_left"], Vec::<String>::new());
        assert_eq!(
            settings.profiles["Profile 1"]["open_keybinds"],
            vec!["F12".to_string()]
        );
        assert_eq!(settings.add_missing_defaults(), 0);
    }

    #[test]
    fn parses_documented_example() {
        let text = r#"{
            "version": 1,
            "activeProfile": "Profile 1",
            "profiles": { "Profile 1": { "move_left": ["A"] } }
        }"#;
        let parsed = Settings::from_json(text).expect("example must parse");
        assert_eq!(parsed.active_profile, "Profile 1");
        assert_eq!(parsed.profiles.len(), 1);
        assert_eq!(parsed.profiles["Profile 1"]["move_left"], vec!["A".to_string()]);
    }

    #[test]
    fn supports_multiple_keys_and_profiles() {
        let text = r#"{
            "version": 1,
            "activeProfile": "Profile 2",
            "profiles": {
                "Profile 1": { "attack": ["Left Click", "R"] },
                "Profile 2": { "move_right": ["D"], "attack": ["R"] }
            }
        }"#;
        let parsed = Settings::from_json(text).expect("multi profile JSON must parse");
        assert_eq!(parsed.active_profile, "Profile 2");
        assert_eq!(parsed.profiles["Profile 1"]["attack"], vec!["Left Click".to_string(), "R".to_string()]);
        let again = Settings::from_json(&parsed.to_json_pretty()).expect("re-serialized JSON must parse");
        assert_eq!(again, parsed);
    }

    #[test]
    fn old_files_without_mouse_get_defaults() {
        let text = r#"{"version":1,"activeProfile":"Profile 1","profiles":{"Profile 1":{"move_left":["A"]}}}"#;
        let parsed = Settings::from_json(text).expect("old file must parse");
        assert_eq!(parsed.mouse, MouseSettings::default());
        let again = Settings::from_json(&parsed.to_json_pretty()).expect("written file must parse");
        assert_eq!(again, parsed);
    }

    #[test]
    fn mouse_settings_round_trip_and_validate() {
        let mut settings = Settings::default();
        settings.mouse = MouseSettings {
            sensitivity: 1.5,
            aim_sensitivity: 0.5,
            vertical_sensitivity: 0.75,
            invert_y: true,
            menu_hover: false,
        };
        let text = settings.to_json_pretty();
        assert!(text.contains("\"invertY\": true"), "text: {text}");
        let parsed = Settings::from_json(&text).expect("custom mouse must parse");
        assert_eq!(parsed, settings);
        assert_eq!(parsed.mouse.field(), "sensitivity=1.5;aimSensitivity=0.5;verticalSensitivity=0.75;invertY=1;menuHover=0");
        let doc = |mouse: &str| {
            format!(
                "{{\"version\":1,\"activeProfile\":\"Profile 1\",\"profiles\":{{\"Profile 1\":{{}}}},\"mouse\":{mouse}}}"
            )
        };
        assert!(Settings::from_json(&doc("{}")).is_ok());
        assert!(Settings::from_json(&doc("{\"sensitivity\":0}")).is_err());
        assert!(Settings::from_json(&doc("{\"sensitivity\":11}")).is_err());
        assert!(Settings::from_json(&doc("{\"aimSensitivity\":\"fast\"}")).is_err());
        assert!(Settings::from_json(&doc("{\"invertY\":1}")).is_err());
        assert!(Settings::from_json(&doc("{\"extra\":true}")).is_err());
        assert!(Settings::from_json(&doc("[]")).is_err());
    }

    #[test]
    fn mouse_fields_update_from_commands() {
        let mut mouse = MouseSettings::default();
        mouse.set("sensitivity", "2.25").expect("sensitivity");
        mouse.set("aimSensitivity", "0.4").expect("aim");
        mouse.set("verticalSensitivity", "0.8").expect("vertical");
        mouse.set("invertY", "1").expect("invert");
        mouse.set("menuHover", "false").expect("hover");
        assert_eq!(mouse.sensitivity, 2.25);
        assert_eq!(mouse.aim_sensitivity, 0.4);
        assert_eq!(mouse.vertical_sensitivity, 0.8);
        assert!(mouse.invert_y);
        assert!(!mouse.menu_hover);
        assert!(mouse.set("sensitivity", "0").is_err());
        assert!(mouse.set("sensitivity", "20").is_err());
        assert!(mouse.set("aimSensitivity", "x").is_err());
        assert!(mouse.set("invertY", "maybe").is_err());
        assert!(mouse.set("unknown", "1").is_err());
    }

    #[test]
    fn rejects_bad_input() {
        assert!(Settings::from_json("not json").is_err());
        assert!(Settings::from_json(r#"{"version": 2, "activeProfile": "P", "profiles": {"P": {}}}"#).is_err());
        assert!(Settings::from_json(r#"{"version": 1, "activeProfile": "P", "profiles": {}}"#).is_err());
        assert!(Settings::from_json(r#"{"version": 1, "activeProfile": "P", "profiles": {"P": {"attack": [1]}}}"#).is_err());
    }
}
