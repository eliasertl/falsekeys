//! The falsekeys settings file (`keybinds.json`), schema version 1.
//!
//! Shape:
//!
//! ```json
//! {
//!   "version": 1,
//!   "activeProfile": "Profile 1",
//!   "profiles": {
//!     "Profile 1": {
//!       "move_left": ["A"]
//!     }
//!   }
//! }
//! ```
//!
//! The DLL owns reading and writing this file. The Keybinds screen edits it
//! through the bridge in later steps. No real action ids are required yet.

use std::collections::BTreeMap;

use crate::json::{quote, Json};

pub const SCHEMA_VERSION: u32 = 1;
pub const DEFAULT_PROFILE: &str = "Profile 1";

/// One profile: action id -> list of key names.
pub type Profile = BTreeMap<String, Vec<String>>;

/// The whole settings file.
#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    pub version: u32,
    pub active_profile: String,
    pub profiles: BTreeMap<String, Profile>,
}

impl Default for Settings {
    fn default() -> Self {
        let mut profile = Profile::new();
        profile.insert("move_left".to_string(), vec!["A".to_string()]);
        let mut profiles = BTreeMap::new();
        profiles.insert(DEFAULT_PROFILE.to_string(), profile);
        Settings {
            version: SCHEMA_VERSION,
            active_profile: DEFAULT_PROFILE.to_string(),
            profiles,
        }
    }
}

impl Settings {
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

        Ok(Settings { version: SCHEMA_VERSION, active_profile, profiles })
    }

    /// Writes the settings in the documented, readable shape.
    pub fn to_json_pretty(&self) -> String {
        let mut out = String::new();
        out.push_str("{\n");
        out.push_str(&format!("  \"version\": {},\n", self.version));
        out.push_str(&format!("  \"activeProfile\": {},\n", quote(&self.active_profile)));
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
    fn rejects_bad_input() {
        assert!(Settings::from_json("not json").is_err());
        assert!(Settings::from_json(r#"{"version": 2, "activeProfile": "P", "profiles": {"P": {}}}"#).is_err());
        assert!(Settings::from_json(r#"{"version": 1, "activeProfile": "P", "profiles": {}}"#).is_err());
        assert!(Settings::from_json(r#"{"version": 1, "activeProfile": "P", "profiles": {"P": {"attack": [1]}}}"#).is_err());
    }
}
