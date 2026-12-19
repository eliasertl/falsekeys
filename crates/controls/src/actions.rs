//! The action table: what a player can bind, with its default keys.
//!
//! Adapted from the default key layouts and action names of truekeys
//! (https://github.com/FiveNine/truekeys, GPL-3.0) by FiveNine. The action
//! ids and labels here are falsekeys' own first set; the DLL does not send
//! game actions yet (that port comes later).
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
    // Vehicles: Cars
    Action { id: "car_boost", label: "Car Boost", default_keys: &["B"] },
    Action { id: "car_duck", label: "Duck in Vehicle", default_keys: &["X"] },
    Action { id: "car_reset", label: "Reset Vehicle", default_keys: &["M"] },
    Action { id: "car_radio_menu", label: "Radio Menu", default_keys: &["Q"] },
    // Vehicles: Motorbikes
    Action { id: "bike_lean", label: "Lean", default_keys: &["Num 8", "Num 5"] },
    Action { id: "bike_rear_brake", label: "Rear Brake", default_keys: &["Q"] },
    // Vehicles: Aircraft
    Action { id: "air_throttle_up", label: "Throttle Up", default_keys: &["W"] },
    Action { id: "air_throttle_down", label: "Throttle Down", default_keys: &["S"] },
    Action { id: "air_yaw_left", label: "Yaw Left", default_keys: &["A"] },
    Action { id: "air_yaw_right", label: "Yaw Right", default_keys: &["D"] },
    Action { id: "air_pitch_down", label: "Pitch Down", default_keys: &["Num 8"] },
    Action { id: "air_pitch_up", label: "Pitch Up", default_keys: &["Num 5"] },
    Action { id: "air_roll_left", label: "Roll Left", default_keys: &["Num 4"] },
    Action { id: "air_roll_right", label: "Roll Right", default_keys: &["Num 6"] },
    // Vehicles: Boats
    Action { id: "boat_accelerate", label: "Boat Accelerate", default_keys: &["W"] },
    Action { id: "boat_brake", label: "Boat Brake", default_keys: &["S"] },
    Action { id: "boat_turn_left", label: "Boat Turn Left", default_keys: &["A"] },
    Action { id: "boat_turn_right", label: "Boat Turn Right", default_keys: &["D"] },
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
    // On Foot: Combat
    Action { id: "attack", label: "Attack", default_keys: &["Left Click"] },
    Action { id: "aim", label: "Aim", default_keys: &["Right Click"] },
    // On Foot: Camera
    Action { id: "look_behind", label: "Look Behind", default_keys: &["C"] },
    Action { id: "next_camera", label: "Next Camera", default_keys: &["V"] },
    // Menus & UI: Navigation
    Action { id: "menu_up", label: "Up", default_keys: &["Up Arrow"] },
    Action { id: "menu_down", label: "Down", default_keys: &["Down Arrow"] },
    Action { id: "menu_left", label: "Left", default_keys: &["Left Arrow"] },
    Action { id: "menu_right", label: "Right", default_keys: &["Right Arrow"] },
    Action { id: "menu_accept", label: "Accept", default_keys: &["Enter"] },
    Action { id: "menu_back", label: "Back", default_keys: &["Left Ctrl"] },
    Action { id: "pause", label: "Pause Menu", default_keys: &["Esc"] },
    // Menus & UI: Map
    Action { id: "map_zoom_in", label: "Zoom In", default_keys: &["Wheel Up"] },
    Action { id: "map_zoom_out", label: "Zoom Out", default_keys: &["Wheel Down"] },
    Action { id: "map_waypoint", label: "Waypoint", default_keys: &["Left Click"] },
    Action { id: "map_marker", label: "Add Marker", default_keys: &["Middle Click"] },
    // Menus & UI: Weapon Wheel
    Action { id: "wheel_prev_item", label: "Previous Item", default_keys: &["Q"] },
    Action { id: "wheel_next_item", label: "Next Item", default_keys: &["E"] },
    Action { id: "wheel_equip", label: "Equip Item", default_keys: &["Left Click"] },
    Action { id: "wheel_pills", label: "Pills", default_keys: &["R"] },
    Action { id: "wheel_adrenaline", label: "Adrenaline", default_keys: &["F"] },
    // Menus & UI: Radio
    Action { id: "radio_prev", label: "Previous Station", default_keys: &["Wheel Up"] },
    Action { id: "radio_next", label: "Next Station", default_keys: &["Wheel Down"] },
    Action { id: "radio_toggle", label: "Radio On / Off", default_keys: &["Left Click"] },
];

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
}
