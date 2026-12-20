//! The action table: what a player can bind, with its default keys.
//!
//! Ported from the default key layouts and control map of truekeys
//! (https://github.com/FiveNine/truekeys, GPL-3.0) by FiveNine: every binding
//! of truekeys' default `truekeys.ini` and docs control map (on foot, aiming,
//! weapon wheel, vehicles, radio, bicycle, boat, aircraft, parachute,
//! lockpicking minigames, menus & map) has a row here. The action ids and
//! labels are falsekeys' own; the DLL does not send game actions yet (that
//! port comes later).
//!
//! The Keybinds page in `lua/falsekeys.luau` lists the same action ids under
//! its tabs and groups. Keep the two lists in step.

/// One bindable action.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Action {
    /// Stable id used in `keybinds.json`.
    pub id: &'static str,
    /// Label shown in the Keybinds screen.
    pub label: &'static str,
    /// Default key names for a new settings file.
    pub default_keys: &'static [&'static str],
}

/// All actions, in screen order: Vehicles, On Foot, Menus & UI.
pub const ACTIONS: &[Action] = &[
    // Vehicles: General
    Action { id: "veh_exit", label: "Exit Vehicle", default_keys: &["F"] },
    Action { id: "veh_accelerate", label: "Accelerate", default_keys: &["W"] },
    Action { id: "veh_brake", label: "Brake / Reverse", default_keys: &["S"] },
    Action { id: "veh_steer_left", label: "Steer Left", default_keys: &["A"] },
    Action { id: "veh_steer_right", label: "Steer Right", default_keys: &["D"] },
    Action { id: "veh_handbrake", label: "Handbrake", default_keys: &["Space"] },
    Action { id: "veh_horn", label: "Horn", default_keys: &["G"] },
    Action { id: "veh_headlights", label: "Headlights", default_keys: &["H"] },
    Action { id: "veh_attack", label: "Drive-by Attack", default_keys: &["Left Click"] },
    Action { id: "veh_aim", label: "Drive-by Aim", default_keys: &["Right Click"] },
    Action { id: "veh_talk", label: "Lock On to Person (hold)", default_keys: &["E"] },
    Action { id: "veh_melee_reload", label: "Vehicle Melee / Reload", default_keys: &["R"] },
    Action { id: "veh_weapon_prev", label: "Vehicle Weapon Previous", default_keys: &["Wheel Up"] },
    Action { id: "veh_weapon_next", label: "Vehicle Weapon Next", default_keys: &["Wheel Down"] },
    Action { id: "veh_indicator_left", label: "Indicator Left", default_keys: &["Left Arrow"] },
    Action { id: "veh_indicator_right", label: "Indicator Right", default_keys: &["Right Arrow"] },
    Action { id: "pressure_meter", label: "Trigger Pressure (tap)", default_keys: &["Left Alt"] },
    // Vehicles: Cars
    Action { id: "car_boost", label: "Car Boost", default_keys: &["B"] },
    Action { id: "car_duck", label: "Duck in Vehicle", default_keys: &["X"] },
    Action { id: "car_reset", label: "Reset Vehicle", default_keys: &["M"] },
    Action { id: "car_radio_menu", label: "Radio Menu (open / close)", default_keys: &["Q"] },
    // Vehicles: Motorbikes
    Action { id: "bike_lean", label: "Lean", default_keys: &["Num 8", "Num 5"] },
    // Vehicles: Bicycles
    Action { id: "bike_rear_brake", label: "Rear Brake", default_keys: &["Q"] },
    Action { id: "bike_bell", label: "Bell", default_keys: &["H"] },
    Action { id: "bike_jump", label: "Bike Jump", default_keys: &["Space"] },
    Action { id: "bike_sprint", label: "Bike Sprint", default_keys: &["Left Shift"] },
    // Vehicles: Aircraft
    Action { id: "air_throttle_up", label: "Throttle Up", default_keys: &["W"] },
    Action { id: "air_throttle_down", label: "Throttle Down", default_keys: &["S"] },
    Action { id: "air_yaw_left", label: "Yaw Left", default_keys: &["A"] },
    Action { id: "air_yaw_right", label: "Yaw Right", default_keys: &["D"] },
    Action { id: "air_pitch_down", label: "Pitch Down", default_keys: &["Num 8"] },
    Action { id: "air_pitch_up", label: "Pitch Up", default_keys: &["Num 5"] },
    Action { id: "air_roll_left", label: "Roll Left", default_keys: &["Num 4"] },
    Action { id: "air_roll_right", label: "Roll Right", default_keys: &["Num 6"] },
    Action { id: "air_target_left", label: "Select Target Left", default_keys: &["Num 7"] },
    Action { id: "air_target_right", label: "Select Target Right", default_keys: &["Num 9"] },
    Action { id: "air_vertical_mode", label: "Vertical Flight Mode", default_keys: &["E"] },
    // Vehicles: Boats
    Action { id: "boat_accelerate", label: "Boat Accelerate", default_keys: &["W"] },
    Action { id: "boat_brake", label: "Boat Brake", default_keys: &["S"] },
    Action { id: "boat_turn_left", label: "Boat Turn Left", default_keys: &["A"] },
    Action { id: "boat_turn_right", label: "Boat Turn Right", default_keys: &["D"] },
    Action { id: "boat_strafe", label: "Boat Strafe", default_keys: &["R"] },
    Action { id: "boat_strafe_right", label: "Boat Strafe Right", default_keys: &["X"] },
    // On Foot: Movement
    Action { id: "move_forward", label: "Move Forward", default_keys: &["W"] },
    Action { id: "move_backward", label: "Move Backward", default_keys: &["S"] },
    Action { id: "move_left", label: "Move Left", default_keys: &["A"] },
    Action { id: "move_right", label: "Move Right", default_keys: &["D"] },
    Action { id: "sprint", label: "Sprint", default_keys: &["Left Shift"] },
    Action { id: "jump", label: "Jump", default_keys: &["Space"] },
    Action { id: "crouch", label: "Crouch", default_keys: &["Left Ctrl"] },
    // On Foot: Actions
    Action { id: "enter_vehicle", label: "Enter Vehicle", default_keys: &["F"] },
    Action { id: "interact", label: "Interact", default_keys: &["E"] },
    Action { id: "cover", label: "Take Cover", default_keys: &["Q"] },
    Action { id: "reload", label: "Reload", default_keys: &["R"] },
    Action { id: "weapon_wheel", label: "Weapon Wheel", default_keys: &["Tab"] },
    Action { id: "quick_throw", label: "Quick Throw", default_keys: &["G"] },
    Action { id: "detonate", label: "Detonate", default_keys: &["T"] },
    Action { id: "ping", label: "Ping", default_keys: &["B"] },
    Action { id: "phone", label: "Phone", default_keys: &["N"] },
    Action { id: "radar_mode", label: "Radar Mode", default_keys: &["Z"] },
    Action { id: "map", label: "Map", default_keys: &["M"] },
    Action { id: "holster", label: "Holster Weapon", default_keys: &["X"] },
    Action { id: "foot_rest", label: "Rest", default_keys: &["Backspace"] },
    Action { id: "quick_use_item", label: "Quick Use Item", default_keys: &["Right Arrow"] },
    Action { id: "drop_weapon", label: "Drop Weapon", default_keys: &["Down Arrow"] },
    Action { id: "answer_phone", label: "Answer Phone / Scope", default_keys: &["Up Arrow"] },
    Action { id: "radio_menu_hold", label: "Radio Menu (hold)", default_keys: &["Left Arrow"] },
    // On Foot: Combat
    Action { id: "attack", label: "Attack", default_keys: &["Left Click"] },
    Action { id: "aim", label: "Aim", default_keys: &["Right Click"] },
    Action { id: "focus_mode", label: "Focus Mode", default_keys: &["Caps Lock", "F14"] },
    Action { id: "switch_shoulder", label: "Switch Shoulder (Aim)", default_keys: &["X"] },
    Action { id: "greet", label: "Greet / Positive Reply", default_keys: &["E"] },
    Action { id: "interact_negative", label: "Dress / Taunt", default_keys: &["F"] },
    // On Foot: Weapons
    Action { id: "weapon_slot_1", label: "Unarmed", default_keys: &["1"] },
    Action { id: "weapon_slot_2", label: "Melee", default_keys: &["2"] },
    Action { id: "weapon_slot_3", label: "Sidearms", default_keys: &["3"] },
    Action { id: "weapon_slot_4", label: "Gadgets", default_keys: &["4"] },
    Action { id: "weapon_slot_5", label: "Long Guns", default_keys: &["5"] },
    Action { id: "weapon_slot_6", label: "Throwables / Other", default_keys: &["6"] },
    Action { id: "weapon_slot_7", label: "Slot 7", default_keys: &["7"] },
    Action { id: "weapon_slot_8", label: "Slot 8", default_keys: &["8"] },
    Action { id: "weapon_slot_9", label: "Slot 9", default_keys: &["9"] },
    Action { id: "weapon_prev", label: "Previous Weapon", default_keys: &["Wheel Up"] },
    Action { id: "weapon_next", label: "Next Weapon", default_keys: &["Wheel Down"] },
    // On Foot: Camera
    Action { id: "look_behind", label: "Look Behind", default_keys: &["C", "Middle Click"] },
    Action { id: "next_camera", label: "Next Camera", default_keys: &["V"] },
    Action { id: "zoom_in", label: "Scope Zoom In", default_keys: &["Wheel Up"] },
    Action { id: "zoom_out", label: "Scope Zoom Out", default_keys: &["Wheel Down"] },
    // On Foot: Parachute
    Action { id: "para_pitch_forward", label: "Pitch Forward", default_keys: &["W"] },
    Action { id: "para_pitch_back", label: "Pitch Back", default_keys: &["S"] },
    Action { id: "para_turn_left", label: "Turn Left", default_keys: &["A"] },
    Action { id: "para_turn_right", label: "Turn Right", default_keys: &["D"] },
    Action { id: "para_deploy", label: "Deploy / Smoke", default_keys: &["Space"] },
    Action { id: "para_detach", label: "Detach", default_keys: &["F"] },
    Action { id: "para_holster", label: "Holster in Parachute", default_keys: &["Tab"] },
    Action { id: "para_brake_left", label: "Left Brake", default_keys: &["Q"] },
    Action { id: "para_brake_right", label: "Right Brake", default_keys: &["E"] },
    // Menus & UI: Navigation
    Action { id: "menu_nav_up", label: "Navigate Up", default_keys: &["W"] },
    Action { id: "menu_nav_down", label: "Navigate Down", default_keys: &["S"] },
    Action { id: "menu_nav_left", label: "Navigate Left", default_keys: &["A"] },
    Action { id: "menu_nav_right", label: "Navigate Right", default_keys: &["D"] },
    Action { id: "menu_up", label: "Up", default_keys: &["Up Arrow"] },
    Action { id: "menu_down", label: "Down", default_keys: &["Down Arrow"] },
    Action { id: "menu_left", label: "Left", default_keys: &["Left Arrow"] },
    Action { id: "menu_right", label: "Right", default_keys: &["Right Arrow"] },
    Action { id: "menu_accept", label: "Accept", default_keys: &["Enter", "Space"] },
    Action { id: "menu_back", label: "Back", default_keys: &["Left Ctrl", "Backspace", "Right Click"] },
    Action { id: "pause", label: "Pause Menu", default_keys: &["Esc", "P"] },
    Action { id: "menu_tab_prev", label: "Previous Tab", default_keys: &["Q"] },
    Action { id: "menu_tab_next", label: "Next Tab", default_keys: &["E"] },
    Action { id: "menu_subtab_prev", label: "Previous Sub-tab", default_keys: &["Page Up"] },
    Action { id: "menu_subtab_next", label: "Next Sub-tab", default_keys: &["Page Down"] },
    Action { id: "menu_option", label: "Option / Add Marker", default_keys: &["R"] },
    Action { id: "menu_extra_option", label: "Extra Option", default_keys: &["Y", "Tab"] },
    Action { id: "menu_delete", label: "Delete", default_keys: &["Delete"] },
    Action { id: "menu_scroll_up", label: "Scroll Up", default_keys: &["Wheel Up"] },
    Action { id: "menu_scroll_down", label: "Scroll Down", default_keys: &["Wheel Down"] },
    // Menus & UI: Map
    Action { id: "map_zoom_in", label: "Zoom In", default_keys: &["Wheel Up"] },
    Action { id: "map_zoom_out", label: "Zoom Out", default_keys: &["Wheel Down"] },
    Action { id: "map_waypoint", label: "Waypoint", default_keys: &["Left Click"] },
    Action { id: "map_marker", label: "Add Marker", default_keys: &["Middle Click"] },
    Action { id: "map_recenter", label: "Recenter Map", default_keys: &["C"] },
    Action { id: "map_2d_view", label: "2D Map View", default_keys: &["V"] },
    Action { id: "map_select", label: "Select / Close Map", default_keys: &["M"] },
    Action { id: "map_tab_prev", label: "Previous Tab (Map)", default_keys: &["Mouse 4"] },
    Action { id: "map_tab_next", label: "Next Tab (Map)", default_keys: &["Mouse 5"] },
    // Menus & UI: Weapon Wheel
    Action { id: "wheel_prev_item", label: "Previous Item", default_keys: &["Q"] },
    Action { id: "wheel_next_item", label: "Next Item", default_keys: &["E"] },
    Action { id: "wheel_equip", label: "Equip Item", default_keys: &["Left Click"] },
    Action { id: "wheel_pills", label: "Pills", default_keys: &["R"] },
    Action { id: "wheel_adrenaline", label: "Adrenaline", default_keys: &["F"] },
    Action { id: "wheel_next_page", label: "Weapons / Items View", default_keys: &["Right Click"] },
    Action { id: "wheel_drop", label: "Drop Item", default_keys: &["Left Ctrl"] },
    Action { id: "wheel_stats", label: "Toggle Stats", default_keys: &["Left Shift"] },
    Action { id: "wheel_tray_left", label: "Tray Left", default_keys: &["Left Arrow"] },
    Action { id: "wheel_tray_right", label: "Tray Right", default_keys: &["Right Arrow"] },
    Action { id: "wheel_up", label: "Flashlight / Audio Up", default_keys: &["Up Arrow"] },
    Action { id: "wheel_down", label: "Audio Down", default_keys: &["Down Arrow"] },
    // Menus & UI: Radio
    Action { id: "radio_prev", label: "Previous Station", default_keys: &[",", "Wheel Up"] },
    Action { id: "radio_next", label: "Next Station", default_keys: &[".", "Wheel Down"] },
    Action { id: "radio_toggle", label: "Radio On / Off", default_keys: &["Left Click"] },
    Action { id: "radio_tabs", label: "Hold + Wheel: Tabs", default_keys: &["Right Click"] },
    Action { id: "radio_episodes", label: "View Episodes (On Demand)", default_keys: &["R"] },
    // Menus & UI: Lockpicking Minigames
    Action { id: "lockpick_up", label: "Left Stick Up", default_keys: &["W"] },
    Action { id: "lockpick_down", label: "Left Stick Down", default_keys: &["S"] },
    Action { id: "lockpick_left", label: "Left Stick Left", default_keys: &["A"] },
    Action { id: "lockpick_right", label: "Left Stick Right", default_keys: &["D"] },
    Action { id: "lockpick_stick_click", label: "Left Stick Click", default_keys: &["Left Shift"] },
    Action { id: "lockpick_right_stick_click", label: "Right Stick Click", default_keys: &["C"] },
    Action { id: "lockpick_abort", label: "Abort", default_keys: &["X"] },
    Action { id: "lockpick_trigger", label: "Snap Gun Trigger", default_keys: &["Left Click"] },
    // Settings
    Action { id: "open_keybinds", label: "Open Keybinds Menu", default_keys: &["F12"] },
];

/// Action id of the Settings shortcut that opens the Keybinds page.
pub const OPEN_KEYBINDS_ID: &str = "open_keybinds";

/// Looks up an action by its id.
pub fn by_id(id: &str) -> Option<&'static Action> {
    ACTIONS.iter().find(|action| action.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn ids_are_unique_and_non_empty() {
        let mut seen = BTreeSet::new();
        for action in ACTIONS {
            assert!(!action.id.is_empty() && !action.label.is_empty());
            assert!(!action.default_keys.is_empty(), "{} has no default", action.id);
            assert!(seen.insert(action.id), "duplicate action id {}", action.id);
        }
    }

    #[test]
    fn looks_up_by_id() {
        assert_eq!(by_id("move_left").map(|a| a.label), Some("Move Left"));
        assert!(by_id("does_not_exist").is_none());
    }

    #[test]
    fn default_keys_have_no_empty_names() {
        for action in ACTIONS {
            for key in action.default_keys {
                assert!(!key.is_empty(), "{} has an empty default key", action.id);
                assert!(!key.contains('|') && !key.contains(';'), "{} has a bad default key '{}'", action.id, key);
            }
        }
    }
}
