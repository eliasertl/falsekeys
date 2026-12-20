//! Bridge payloads written by the falsekeys DLL.
//!
//! The VISE Luau sandbox has no file access, so the Keybinds page reads the
//! plugin status through VISE's own command mailbox:
//!
//!   `%LOCALAPPDATA%\VISE\custom_menu_cmd.json`
//!
//! VISE's `vise.menu.poll_cmd()` returns the raw contents of that file to a
//! script that is only a reader (our page never calls `vise.menu.sync`). The
//! DLL rewrites the file every second with `"owner":"falsekeys"` and a new
//! `seq`, so the page can tell a live plugin from a stale file or no plugin.

use crate::json::escape_string;

pub const OWNER: &str = "falsekeys";

/// Status of one running falsekeys plugin instance.
#[derive(Debug, Clone, PartialEq)]
pub struct Status {
    pub version: String,
    pub profile: String,
    /// All profile names joined by `|` (see [`crate::settings::Settings::profile_names`]).
    pub profiles: String,
    /// Active profile bindings: `action_id=Key1|Key2;...` (see
    /// [`crate::settings::Settings::bindings_field`]).
    pub bindings: String,
    /// Mouse settings: `sensitivity=1;aimSensitivity=0.7;...` (see
    /// [`crate::settings::MouseSettings::field`]).
    pub mouse: String,
    pub pid: u32,
    pub updated_unix: u64,
    pub seq: u64,
}

impl Status {
    /// The human-readable status file (`%LOCALAPPDATA%\falsekeys\status.json`).
    pub fn status_json(&self) -> String {
        format!(
            "{{\"running\":true,\"version\":\"{}\",\"profile\":\"{}\",\"profiles\":\"{}\",\"bindings\":\"{}\",\"mouse\":\"{}\",\"pid\":{},\"updated\":{},\"seq\":{}}}",
            escape_string(&self.version),
            escape_string(&self.profile),
            escape_string(&self.profiles),
            escape_string(&self.bindings),
            escape_string(&self.mouse),
            self.pid,
            self.updated_unix,
            self.seq
        )
    }

    /// The VISE command mailbox payload. It also looks like a harmless
    /// `vise-menu` action command so other readers ignore it safely; the page
    /// only accepts payloads that carry our `owner` marker.
    pub fn mailbox_json(&self) -> String {
        let profile = escape_string(&self.profile);
        format!(
            "{{\"owner\":\"{}\",\"session\":\"{}\",\"seq\":{},\"menu_id\":\"{}\",\"item_id\":\"status\",\"type\":\"action\",\"value\":\"{}\",\"running\":true,\"version\":\"{}\",\"profile\":\"{}\",\"profiles\":\"{}\",\"bindings\":\"{}\",\"mouse\":\"{}\",\"pid\":{},\"updated\":{}}}",
            OWNER,
            OWNER,
            self.seq,
            OWNER,
            profile,
            escape_string(&self.version),
            escape_string(&self.profile),
            escape_string(&self.profiles),
            escape_string(&self.bindings),
            escape_string(&self.mouse),
            self.pid,
            self.updated_unix
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::json::Json;

    fn sample() -> Status {
        Status {
            version: "0.1.0".to_string(),
            profile: "Profile 1".to_string(),
            profiles: "Profile 1|Profile 2".to_string(),
            bindings: "move_left=A;bike_lean=Num 8|Num 5".to_string(),
            mouse: "sensitivity=1;aimSensitivity=0.7;verticalSensitivity=1;invertY=0;menuHover=1".to_string(),
            pid: 4321,
            updated_unix: 1_800_000_000,
            seq: 7,
        }
    }

    #[test]
    fn status_json_is_valid_json_with_fields() {
        let value = Json::parse(&sample().status_json()).expect("status JSON must parse");
        let obj = value.as_object().unwrap();
        assert_eq!(obj.get("running").unwrap(), &Json::Bool(true));
        assert_eq!(obj.get("version").unwrap().as_str(), Some("0.1.0"));
        assert_eq!(obj.get("profile").unwrap().as_str(), Some("Profile 1"));
        assert_eq!(obj.get("profiles").unwrap().as_str(), Some("Profile 1|Profile 2"));
        assert_eq!(
            obj.get("mouse").unwrap().as_str(),
            Some("sensitivity=1;aimSensitivity=0.7;verticalSensitivity=1;invertY=0;menuHover=1")
        );
        assert_eq!(obj.get("pid").unwrap().as_f64(), Some(4321.0));
        assert_eq!(obj.get("seq").unwrap().as_f64(), Some(7.0));
    }

    #[test]
    fn mailbox_json_is_valid_and_marked() {
        let text = sample().mailbox_json();
        let value = Json::parse(&text).expect("mailbox JSON must parse");
        let obj = value.as_object().unwrap();
        assert_eq!(obj.get("owner").unwrap().as_str(), Some("falsekeys"));
        assert_eq!(obj.get("profile").unwrap().as_str(), Some("Profile 1"));
        assert_eq!(obj.get("profiles").unwrap().as_str(), Some("Profile 1|Profile 2"));
        assert_eq!(obj.get("version").unwrap().as_str(), Some("0.1.0"));
        assert_eq!(obj.get("bindings").unwrap().as_str(), Some("move_left=A;bike_lean=Num 8|Num 5"));
        assert!(obj.get("mouse").unwrap().as_str().is_some_and(|m| m.contains("menuHover=1")));
        assert_eq!(obj.get("type").unwrap().as_str(), Some("action"));
        assert_eq!(obj.get("seq").unwrap().as_f64(), Some(7.0));
        assert!(text.contains("\"owner\":\"falsekeys\""));
    }

    #[test]
    fn escapes_special_characters_in_profile_name() {
        let mut status = sample();
        status.profile = "My \"Profile\"".to_string();
        let text = status.mailbox_json();
        let value = Json::parse(&text).expect("escaped mailbox JSON must parse");
        assert_eq!(value.as_object().unwrap().get("profile").unwrap().as_str(), Some("My \"Profile\""));
    }
}
