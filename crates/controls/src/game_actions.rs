//! Which of the game's own input actions each falsekeys action drives.
//!
//! The game reads its `INPUT_*` actions (`ACTION_HASH_TABLE` in the DLL) and
//! decides by itself which ones are active on foot, in a vehicle, aiming, and
//! so on. falsekeys can therefore send every action of the active profile at
//! once: the game ignores the ones that do not belong to the current state.
//!
//! The lists are adapted from truekeys' default `config/truekeys.ini`
//! (https://github.com/FiveNine/truekeys, GPL-3.0) by FiveNine: each falsekeys
//! action id takes the game actions truekeys' default binding sends for that
//! function (including its `@` stick groups). truekeys is credited in NOTICE.
//!
//! A negative value is a stick half (up / left = -1); several keys on one game
//! action add up, so W and S cancel out. The on-foot native keys of truekeys'
//! `[native]` section are in `input.rs` (`NATIVE_KEYS`): those game actions
//! are driven by the game itself from a key falsekeys queues into its input
//! queue, and the other on-foot actions still go as values. Actions whose
//! truekeys path uses the weapon equip function are left empty here; they
//! come in the weapons step.

/// One game action and the value this binding gives it.
pub type Target = (&'static str, f32);

const LS_UP: &[Target] = &[
    ("PARACHUTE_PITCH_UD", -1.0),
    ("PARACHUTE_PITCH_UP_ONLY", 1.0),
    ("LOCKPICK_LEFT_UD", -1.0),
    ("MOVE_UD", -1.0),
    ("MOVE_UP_ONLY", 1.0),
    ("SCRIPT_LEFT_AXIS_Y", -1.0),
    ("FRONTEND_AXIS_Y", -1.0),
    ("SPORTS_LEFT_AXIS_Y", -1.0),
    ("FRONTEND_NAV_UP", 1.0),
    ("GAME_MENU_STICK_UP", 1.0),
    ("SCRIPTED_FLY_UD", -1.0),
    ("MINIGAME_MOVE_UD", -1.0),
    ("MINIGAME_ROTATE_LEFT_STICK_Y", -1.0),
    ("INSPECT_UD", -1.0),
    ("VEH_MOVE_UD", -1.0),
    ("GAME_MENU_LEFT_AXIS_Y", -1.0),
    ("MINIGAME_FISHING_LEFT_AXIS_Y", -1.0),
];

const LS_DOWN: &[Target] = &[
    ("PARACHUTE_PITCH_UD", 1.0),
    ("PARACHUTE_PITCH_DOWN_ONLY", 1.0),
    ("LOCKPICK_LEFT_UD", 1.0),
    ("MOVE_UD", 1.0),
    ("MOVE_DOWN_ONLY", 1.0),
    ("SCRIPT_LEFT_AXIS_Y", 1.0),
    ("FRONTEND_AXIS_Y", 1.0),
    ("SPORTS_LEFT_AXIS_Y", 1.0),
    ("FRONTEND_NAV_DOWN", 1.0),
    ("GAME_MENU_STICK_DOWN", 1.0),
    ("SCRIPTED_FLY_UD", 1.0),
    ("MINIGAME_MOVE_UD", 1.0),
    ("MINIGAME_ROTATE_LEFT_STICK_Y", 1.0),
    ("INSPECT_UD", 1.0),
    ("VEH_MOVE_UD", 1.0),
    ("GAME_MENU_LEFT_AXIS_Y", 1.0),
    ("MINIGAME_FISHING_LEFT_AXIS_Y", 1.0),
];

const LS_LEFT: &[Target] = &[
    ("PARACHUTE_TURN_LR", -1.0),
    ("PARACHUTE_TURN_LEFT_ONLY", 1.0),
    ("LOCKPICK_LEFT_LR", -1.0),
    ("MOVE_LR", -1.0),
    ("MOVE_LEFT_ONLY", 1.0),
    ("SCRIPT_LEFT_AXIS_X", -1.0),
    ("FRONTEND_AXIS_X", -1.0),
    ("SPORTS_LEFT_AXIS_X", -1.0),
    ("FRONTEND_NAV_LEFT", 1.0),
    ("GAME_MENU_STICK_LEFT", 1.0),
    ("SCRIPTED_FLY_LR", -1.0),
    ("MINIGAME_MOVE_LR", -1.0),
    ("MINIGAME_ROTATE_LEFT_STICK_X", -1.0),
    ("INSPECT_LR", -1.0),
    ("MINIGAME_FISHING_LEFT_AXIS_X", -1.0),
];

const LS_RIGHT: &[Target] = &[
    ("PARACHUTE_TURN_LR", 1.0),
    ("PARACHUTE_TURN_RIGHT_ONLY", 1.0),
    ("LOCKPICK_LEFT_LR", 1.0),
    ("MOVE_LR", 1.0),
    ("MOVE_RIGHT_ONLY", 1.0),
    ("SCRIPT_LEFT_AXIS_X", 1.0),
    ("FRONTEND_AXIS_X", 1.0),
    ("SPORTS_LEFT_AXIS_X", 1.0),
    ("FRONTEND_NAV_RIGHT", 1.0),
    ("GAME_MENU_STICK_RIGHT", 1.0),
    ("SCRIPTED_FLY_LR", 1.0),
    ("MINIGAME_MOVE_LR", 1.0),
    ("MINIGAME_ROTATE_LEFT_STICK_X", 1.0),
    ("INSPECT_LR", 1.0),
    ("MINIGAME_FISHING_LEFT_AXIS_X", 1.0),
];

const STEER_LEFT: &[Target] = &[
    ("LOCKPICK_LEFT_LR", -1.0),
    ("VEH_MOVE_LR", -1.0),
    ("VEH_MOVE_LEFT_ONLY", 1.0),
    ("VEH_CAR_TURN_LR", -1.0),
    ("VEH_CAR_TURN_LEFT_ONLY", 1.0),
    ("VEH_BOAT_TURN_LR", -1.0),
    ("MOVE_LR", -1.0),
    ("MOVE_LEFT_ONLY", 1.0),
];

const STEER_RIGHT: &[Target] = &[
    ("LOCKPICK_LEFT_LR", 1.0),
    ("VEH_MOVE_LR", 1.0),
    ("VEH_MOVE_RIGHT_ONLY", 1.0),
    ("VEH_CAR_TURN_LR", 1.0),
    ("VEH_CAR_TURN_RIGHT_ONLY", 1.0),
    ("VEH_BOAT_TURN_LR", 1.0),
    ("MOVE_LR", 1.0),
    ("MOVE_RIGHT_ONLY", 1.0),
];

const PITCH_DOWN: &[Target] = &[
    ("VEH_FLY_PITCH_UD", -1.0),
    ("VEH_FLY_PITCH_DOWN_ONLY", 1.0),
    ("VEH_PLANE_PITCH_UD", -1.0),
    ("VEH_PLANE_PITCH_DOWN_ONLY", 1.0),
    ("VEH_MOVE_UD", -1.0),
    ("MOVE_UD", -1.0),
];

const PITCH_UP: &[Target] = &[
    ("VEH_FLY_PITCH_UD", 1.0),
    ("VEH_FLY_PITCH_UP_ONLY", 1.0),
    ("VEH_PLANE_PITCH_UD", 1.0),
    ("VEH_PLANE_PITCH_UP_ONLY", 1.0),
    ("VEH_MOVE_UD", 1.0),
    ("MOVE_UD", 1.0),
];

const ROLL_LEFT: &[Target] = &[
    ("VEH_FLY_ROLL_LR", -1.0),
    ("VEH_FLY_ROLL_LEFT_ONLY", 1.0),
    ("VEH_PLANE_ROLL_LR", -1.0),
    ("VEH_PLANE_ROLL_LEFT_ONLY", 1.0),
    ("VEH_MOVE_LR", -1.0),
    ("MOVE_LR", -1.0),
];

const ROLL_RIGHT: &[Target] = &[
    ("VEH_FLY_ROLL_LR", 1.0),
    ("VEH_FLY_ROLL_RIGHT_ONLY", 1.0),
    ("VEH_PLANE_ROLL_LR", 1.0),
    ("VEH_PLANE_ROLL_RIGHT_ONLY", 1.0),
    ("VEH_MOVE_LR", 1.0),
    ("MOVE_LR", 1.0),
];

/// The game actions an action id drives. `key_name` is the key that was
/// pressed: the two-key actions of the stick (bike lean) give each key its
/// direction.
pub fn targets(action_id: &str, key_name: &str) -> &'static [Target] {
    if action_id == "bike_lean" {
        // truekeys: Num8 = up (-1), Num5 = down (+1), with the arm actions.
        let lower = key_name.trim().to_ascii_lowercase();
        if lower == "num 8" {
            return &[
                ("VEH_ARTICULATED_ARM_MOVE_UD", -1.0),
                ("VEH_MOVE_UD", -1.0),
            ];
        }
        if lower == "num 5" {
            return &[
                ("VEH_ARTICULATED_ARM_MOVE_UD", 1.0),
                ("VEH_MOVE_UD", 1.0),
            ];
        }
    }
    match action_id {
        // Vehicles: General
        "veh_exit" => &[("VEH_EXIT", 1.0)],
        "veh_accelerate" => &[
            ("VEH_ACCELERATE", 1.0),
            ("VEH_CAR_ACCELERATE", 1.0),
            ("LOCKPICK_LEFT_UD", -1.0),
        ],
        "veh_brake" => &[
            ("VEH_BRAKE", 1.0),
            ("VEH_CAR_BRAKE", 1.0),
            ("VEH_PUSHBIKE_FRONT_BRAKE", 1.0),
            ("VEH_FLY_THROTTLE_DOWN", 1.0),
            ("VEH_PLANE_THROTTLE_DOWN", 1.0),
            ("LOCKPICK_LEFT_UD", 1.0),
        ],
        "veh_steer_left" => STEER_LEFT,
        "veh_steer_right" => STEER_RIGHT,
        "veh_handbrake" => &[
            ("VEH_HANDBRAKE", 1.0),
            ("VEH_HANDBRAKE_ALT", 1.0),
            ("VEH_PUSHBIKE_JUMP", 1.0),
            ("VEH_JUMP", 1.0),
            ("VEH_TRAVERSAL", 1.0),
            ("VEH_DROP_PROJECTILE", 1.0),
            ("VEH_HELI_STRAFE", 1.0),
            ("VEH_OAR_DRIVEN_BOAT_SPRINT", 1.0),
            ("VEH_WHEELCHAIR_ACCELERATE", 1.0),
        ],
        "veh_horn" => &[
            ("VEH_HORN", 1.0),
            ("VEH_QUICK_ABILITY_TAP", 1.0),
            ("VEH_QUICK_ABILITY_HOLD", 1.0),
            ("VEH_QUICK_ABILITY_HOLD_DELAYED", 1.0),
            ("VEH_QUICK_ABILITY_HOLD_TRIGGER", 1.0),
        ],
        "veh_headlights" => &[
            ("VEH_HEADLIGHT_NEXT", 1.0),
            ("VEH_SHUFFLE", 1.0),
            ("VEH_PUSHBIKE_BELL", 1.0),
            ("INTERACT_LOCKON_NEG", 1.0),
            ("INTERACT_NEG", 1.0),
        ],
        "veh_attack" => &[
            ("VEH_ATTACK", 1.0),
            ("VEH_CAR_ATTACK", 1.0),
            ("VEH_PASSENGER_ATTACK", 1.0),
            ("VEH_FLY_ATTACK", 1.0),
            ("VEH_PLANE_ATTACK", 1.0),
            ("VEH_BOAT_ATTACK", 1.0),
            ("VEH_ARTICULATED_ARM_ATTACHMENT", 1.0),
        ],
        "veh_aim" => &[
            ("VEH_AIM", 1.0),
            ("VEH_CAR_AIM", 1.0),
            ("VEH_PASSENGER_AIM", 1.0),
            ("VEH_BOAT_AIM", 1.0),
            ("VEH_PLANE_AIM", 1.0),
        ],
        "veh_talk" => &[
            ("INTERACT_LOCKON_VEH", 1.0),
            ("VEH_FLY_VERTICAL_FLIGHT_MODE", 1.0),
        ],
        "veh_melee_reload" => &[
            ("VEHICLE_MELEE", 1.0),
            ("VEH_RELOAD", 1.0),
            ("VEHICLE_CALLOUT", 1.0),
            ("VEH_TRANSITION", 1.0),
            ("VEH_SMASH_WINDOW", 1.0),
            ("VEH_DOCK", 1.0),
            ("VEH_UNDOCK", 1.0),
            ("VEH_BOAT_STRAFE", 1.0),
            ("VEH_BOAT_STRAFE_LEFT", 1.0),
            ("VEH_COUNTER_JACKING", 1.0),
            ("VEH_WHEELCHAIR_HANDBRAKE", 1.0),
            ("VEH_ARTICULATED_ARM_STICK", 1.0),
        ],
        "veh_weapon_prev" => &[
            ("VEH_SELECT_PREV_WEAPON", 1.0),
            ("VEH_FLY_SELECT_PREV_WEAPON", 1.0),
        ],
        "veh_weapon_next" => &[
            ("VEH_SELECT_NEXT_WEAPON", 1.0),
            ("VEH_FLY_SELECT_NEXT_WEAPON", 1.0),
        ],
        "veh_indicator_left" => &[
            ("VEH_INDICATOR_LEFT", 1.0),
            ("VEH_TOGGLE_EXTERIOR", 1.0),
            ("VEH_DRIVE_ASSIST", 1.0),
            ("VEH_RADIO_ON_OFF", 1.0),
        ],
        "veh_indicator_right" => &[
            ("VEH_INDICATOR_RIGHT", 1.0),
            ("VEH_HEADLIGHT", 1.0),
            ("VEH_ROOF", 1.0),
            ("VEH_GRAPPLING_HOOK", 1.0),
            ("VEH_TOGGLE_HOOK_ATTACH", 1.0),
            ("VEH_TRAIN_DECOUPLE", 1.0),
        ],
        // Vehicles: Cars
        "car_boost" => &[("VEH_CAR_BOOST", 1.0)],
        "car_duck" => &[
            ("VEH_DUCK", 1.0),
            ("VEH_AUTODRIVE_TOGGLE", 1.0),
            ("VEH_DETACH", 1.0),
            ("VEH_SLIM_JIM_ABORT", 1.0),
            ("VEH_ABORT", 1.0),
            ("VEH_PUBLIC_TRANSPORT_EMERGENCY_STOP_ON_DOOR", 1.0),
            ("VEH_BOAT_STRAFE_RIGHT", 1.0),
        ],
        "car_reset" => &[("VEHICLE_RESET", 1.0)],
        // Vehicles: Bicycles
        "bike_rear_brake" => &[("VEH_PUSHBIKE_REAR_BRAKE", 1.0)],
        "bike_bell" => &[("VEH_PUSHBIKE_BELL", 1.0)],
        "bike_jump" => &[("VEH_PUSHBIKE_JUMP", 1.0)],
        "bike_sprint" => &[("VEH_PUSHBIKE_SPRINT_ALT", 1.0)],
        // Vehicles: Aircraft
        "air_throttle_up" => &[
            ("VEH_FLY_THROTTLE_UP", 1.0),
            ("VEH_PLANE_THROTTLE_UP", 1.0),
        ],
        "air_throttle_down" => &[
            ("VEH_FLY_THROTTLE_DOWN", 1.0),
            ("VEH_PLANE_THROTTLE_DOWN", 1.0),
        ],
        "air_yaw_left" => &[
            ("VEH_FLY_YAW_LEFT", 1.0),
            ("VEH_PLANE_YAW_LEFT", 1.0),
        ],
        "air_yaw_right" => &[
            ("VEH_FLY_YAW_RIGHT", 1.0),
            ("VEH_PLANE_YAW_RIGHT", 1.0),
        ],
        "air_pitch_down" => PITCH_DOWN,
        "air_pitch_up" => PITCH_UP,
        "air_roll_left" => ROLL_LEFT,
        "air_roll_right" => ROLL_RIGHT,
        "air_target_left" => &[("VEH_FLY_SELECT_TARGET_LEFT", 1.0)],
        "air_target_right" => &[("VEH_FLY_SELECT_TARGET_RIGHT", 1.0)],
        "air_vertical_mode" => &[("VEH_FLY_VERTICAL_FLIGHT_MODE", 1.0)],
        // Vehicles: Boats
        "boat_accelerate" => &[
            ("VEH_BOAT_ACCELERATE", 1.0),
            ("VEH_OAR_DRIVEN_BOAT_ACCELERATE", 1.0),
        ],
        "boat_brake" => &[("VEH_BOAT_BRAKE", 1.0)],
        "boat_turn_left" => &[
            ("LOCKPICK_LEFT_LR", -1.0),
            ("VEH_BOAT_TURN_LR", -1.0),
            ("VEH_BOAT_TURN_LEFT_ONLY", 1.0),
            ("VEH_MOVE_LR", -1.0),
        ],
        "boat_turn_right" => &[
            ("LOCKPICK_LEFT_LR", 1.0),
            ("VEH_BOAT_TURN_LR", 1.0),
            ("VEH_BOAT_TURN_RIGHT_ONLY", 1.0),
            ("VEH_MOVE_LR", 1.0),
        ],
        "boat_strafe" => &[
            ("VEH_BOAT_STRAFE", 1.0),
            ("VEH_BOAT_STRAFE_LEFT", 1.0),
        ],
        "boat_strafe_right" => &[("VEH_BOAT_STRAFE_RIGHT", 1.0)],
        // On Foot: Movement
        "move_forward" => LS_UP,
        "move_backward" => LS_DOWN,
        "move_left" => LS_LEFT,
        "move_right" => LS_RIGHT,
        "sprint" => &[("SPRINT", 1.0), ("VEH_PUSHBIKE_SPRINT_ALT", 1.0)],
        "jump" => &[
            ("JUMP", 1.0),
            ("DIVE_ASCEND", 1.0),
            ("PARACHUTE_DEPLOY", 1.0),
            ("PARACHUTE_SMOKE", 1.0),
            ("COVER_TRANSITION", 1.0),
            ("MELEE_BLOCK", 1.0),
            ("MELEE_COUNTER", 1.0),
            ("SKIP_SEQUENCE", 1.0),
            ("CONTEXT_A", 1.0),
            ("THROWABLE_DECREASE_THROW_SPEED", 1.0),
            ("PICKUP_CARRIABLE", 1.0),
            ("REVIVE", 1.0),
            ("CATCH", 1.0),
            ("CONTEXT_ACTION_ALT", 1.0),
        ],
        "crouch" => &[
            ("DUCK", 1.0),
            ("DIVE", 1.0),
            ("CONTEXT_B", 1.0),
            ("CONTEXT_ACTION", 1.0),
            ("PING_REMOVE_OBJECTIVE", 1.0),
            ("THROWABLE_ACTION", 1.0),
        ],
        // On Foot: Actions
        "enter_vehicle" => &[
            ("ENTER", 1.0),
            ("QUICK_SWAP_WEAPON", 1.0),
            ("PARACHUTE_DETACH", 1.0),
            // the pad's X reply (taunt) while locked on to a person
            ("INTERACT_LOCKON_NEG", 1.0),
            ("INTERACT_NEG", 1.0),
        ],
        "interact" => &[
            ("CONTEXT", 1.0),
            ("CONTEXT_Y", 1.0),
            ("LOOT", 1.0),
            ("TALK", 1.0),
            ("INTERACT_LOCKON_Y", 1.0),
            ("PICKUP", 1.0),
            // the pad's A reply (greet) while locked on to a person
            ("INTERACT_LOCKON_POS", 1.0),
            ("INTERACT_POS", 1.0),
        ],
        "cover" => &[
            ("COVER", 1.0),
            ("COVER_AIM", 1.0),
            ("SPECIAL_ABILITY_ACTION", 1.0),
        ],
        "reload" => &[
            ("RELOAD", 1.0),
            ("MELEE_FIRE", 1.0),
            ("MELEE_FIRE_HOLD_ON", 1.0),
            ("MELEE_GRAPPLE", 1.0),
            ("MELEE_GRAPPLE_HOLD_ON", 1.0),
            ("MELEE_GRAPPLE_AUTO_GRAB", 1.0),
            ("MELEE_GRAPPLE_RELEASE", 1.0),
            ("THROW_CANCEL", 1.0),
            ("CONTEXT_X", 1.0),
            // truekeys [foot] R = key:F23: the punches and grapple attacks too
            ("MELEE_ATTACK", 1.0),
            ("MELEE_ATTACK_HOLD_ON", 1.0),
            ("MELEE_ATTACK_LIGHT", 1.0),
            ("MELEE_ATTACK_HEAVY", 1.0),
            ("MELEE_ATTACK_COMBO", 1.0),
            ("MELEE_GRAPPLE_ATTACK", 1.0),
            ("MELEE_GRAPPLE_ATTACK_HOLD_ON", 1.0),
            ("MELEE_GRAPPLE_ATTACK_LIGHT", 1.0),
            ("MELEE_GRAPPLE_ATTACK_HEAVY", 1.0),
        ],
        "weapon_wheel" => &[
            ("OPEN_WHEEL_MENU", 1.0),
            ("ID_34B", 1.0),
            ("PREV_CAMERA", 1.0),
            ("TOGGLE_HOLSTER", 1.0),
        ],
        "quick_throw" => &[("QUICK_THROW", 1.0), ("QUICK_THROW_AIM", 1.0)],
        "detonate" => &[("DETONATE", 1.0)],
        "ping" => &[("PING", 1.0)],
        "phone" => &[("PHONE", 1.0)],
        "radar_mode" => &[
            ("SELECT_RADAR_MODE", 1.0),
            ("MAINTAIN_RADAR_MODE", 1.0),
            ("REVEAL_HUD", 1.0),
        ],
        "map" => &[
            ("MAP", 1.0),
            ("MULTIPLAYER_INFO", 1.0),
            ("PLAYER_TASKLOG", 1.0),
            ("REGULAR_RADAR", 1.0),
            ("SCRIPT_SELECT", 1.0),
            ("FRONTEND_SOCIAL_CLUB", 1.0),
            ("FRONTEND_SELECT", 1.0),
            ("GAME_MENU_SELECT", 1.0),
            ("MAP_MENU_SELECT", 1.0),
            ("FEED_INTERACT", 1.0),
        ],
        "holster" => &[("TOGGLE_HOLSTER", 1.0)],
        "foot_rest" => &[("DYNAMIC_REST_SCENARIO", 1.0)],
        "quick_use_item" => &[
            ("OPEN_PHOTO_MODE", 1.0),
            ("SHOW_SWITCH_CHARACTER", 1.0),
            ("TAG_TARGET", 1.0),
            ("SWITCH_FIRING_MODE", 1.0),
            ("WEAPON_SPECIAL_TWO", 1.0),
            ("QUICK_USE_ITEM", 1.0),
            ("OPEN_POCKET_MENU", 1.0),
        ],
        "drop_weapon" => &[
            ("DROP_WEAPON", 1.0),
            ("CINEMATIC_CAM_EXIT", 1.0),
            ("INTERACT_OPTION2", 1.0),
            ("SCRIPT_PAD_DOWN", 1.0),
        ],
        "answer_phone" => &[
            ("PHONE_RESPOND", 1.0),
            ("PHONE_CAMERA_TAP", 1.0),
            ("TOGGLE_WEAPON_SCOPE", 1.0),
            ("WEAPON_SPECIAL", 1.0),
            ("INTERACT_OPTION1", 1.0),
            ("SCRIPT_PAD_UP", 1.0),
        ],
        // On Foot: Combat
        // truekeys [melee] left click = key:F23; the game only takes the
        // punches from a native key while unarmed
        "attack" => &[
            ("ATTACK", 1.0),
            ("DRAW_WEAPON", 1.0),
            ("MELEE_ATTACK", 1.0),
            ("MELEE_ATTACK_HOLD_ON", 1.0),
            ("MELEE_ATTACK_LIGHT", 1.0),
            ("MELEE_ATTACK_HEAVY", 1.0),
            ("MELEE_ATTACK_COMBO", 1.0),
            ("MELEE_GRAPPLE_ATTACK", 1.0),
            ("MELEE_GRAPPLE_ATTACK_HOLD_ON", 1.0),
            ("MELEE_GRAPPLE_ATTACK_LIGHT", 1.0),
            ("MELEE_GRAPPLE_ATTACK_HEAVY", 1.0),
        ],
        "aim" => &[("AIM", 1.0), ("INTERACT_LOCKON", 1.0), ("MELEE_STRAFE", 1.0)],
        "focus_mode" => &[("SPECIAL_ABILITY", 1.0)],
        "switch_shoulder" => &[("SWITCH_SHOULDER", 1.0)],
        "greet" => &[("INTERACT_LOCKON_POS", 1.0), ("INTERACT_POS", 1.0)],
        "interact_negative" => &[("INTERACT_LOCKON_NEG", 1.0), ("INTERACT_NEG", 1.0)],
        // On Foot: Weapons
        "weapon_prev" => &[("SELECT_PREV_WEAPON", 1.0)],
        "weapon_next" => &[("SELECT_NEXT_WEAPON", 1.0)],
        // On Foot: Camera
        "look_behind" => &[("LOOK_BEHIND", 1.0)],
        // truekeys [aim] V = key:F19 (aim down the sight while aiming); on foot
        // the game ignores ACCURATE_AIM and changes the camera
        "next_camera" => &[("NEXT_CAMERA", 1.0), ("ACCURATE_AIM", 1.0)],
        // truekeys [aim] WheelUp = key:F17 tap:key:F19
        "zoom_in" => &[("SNIPER_ZOOM_IN_SECONDARY", 1.0), ("ACCURATE_AIM", 1.0)],
        "zoom_out" => &[("SNIPER_ZOOM_OUT_SECONDARY", 1.0)],
        // On Foot: Parachute
        "para_pitch_forward" => &[
            ("PARACHUTE_PITCH_UD", -1.0),
            ("PARACHUTE_PITCH_UP_ONLY", 1.0),
        ],
        "para_pitch_back" => &[
            ("PARACHUTE_PITCH_UD", 1.0),
            ("PARACHUTE_PITCH_DOWN_ONLY", 1.0),
        ],
        "para_turn_left" => &[
            ("PARACHUTE_TURN_LR", -1.0),
            ("PARACHUTE_TURN_LEFT_ONLY", 1.0),
        ],
        "para_turn_right" => &[
            ("PARACHUTE_TURN_LR", 1.0),
            ("PARACHUTE_TURN_RIGHT_ONLY", 1.0),
        ],
        "para_deploy" => &[("PARACHUTE_DEPLOY", 1.0), ("PARACHUTE_SMOKE", 1.0)],
        "para_detach" => &[("PARACHUTE_DETACH", 1.0)],
        "para_holster" => &[("PARACHUTE_TOGGLE_HOLSTER", 1.0)],
        "para_brake_left" => &[("PARACHUTE_BRAKE_LEFT", 1.0)],
        "para_brake_right" => &[("PARACHUTE_BRAKE_RIGHT", 1.0)],
        // Menus & UI: Navigation
        "menu_nav_up" => &[("FRONTEND_NAV_UP", 1.0), ("GAME_MENU_STICK_UP", 1.0)],
        "menu_nav_down" => &[("FRONTEND_NAV_DOWN", 1.0), ("GAME_MENU_STICK_DOWN", 1.0)],
        "menu_nav_left" => &[
            ("FRONTEND_NAV_LEFT", 1.0),
            ("GAME_MENU_STICK_LEFT", 1.0),
            ("SHOP_MENU_STICK_LEFT", 1.0),
            ("SHOP_MENU_LEFT", 1.0),
        ],
        "menu_nav_right" => &[
            ("FRONTEND_NAV_RIGHT", 1.0),
            ("GAME_MENU_STICK_RIGHT", 1.0),
            ("SHOP_MENU_STICK_RIGHT", 1.0),
            ("SHOP_MENU_RIGHT", 1.0),
        ],
        "menu_up" => &[
            ("FRONTEND_UP", 1.0),
            ("FRONTEND_MAP_NAV_UP", 1.0),
            ("GAME_MENU_UP", 1.0),
            ("GAME_MENU_UP_ALT", 1.0),
        ],
        "menu_down" => &[
            ("FRONTEND_DOWN", 1.0),
            ("FRONTEND_MAP_NAV_DOWN", 1.0),
            ("GAME_MENU_DOWN", 1.0),
            ("GAME_MENU_DOWN_ALT", 1.0),
        ],
        "menu_left" => &[
            ("FRONTEND_LEFT", 1.0),
            ("FRONTEND_LEADERBOARD", 1.0),
            ("FRONTEND_MAP_NAV_LEFT", 1.0),
            ("GAME_MENU_LEFT", 1.0),
            ("GAME_MENU_DECREASE_AMOUNT", 1.0),
            ("GAME_MENU_DECREASE_SLIDER", 1.0),
            ("DOCUMENT_PAGE_NEXT", 1.0),
            ("MAP_MENU_LEFT", 1.0),
            ("GAME_MENU_LEFT_ALT", 1.0),
        ],
        "menu_right" => &[
            ("FRONTEND_RIGHT", 1.0),
            ("FRONTEND_MAP_NAV_RIGHT", 1.0),
            ("GAME_MENU_RIGHT", 1.0),
            ("GAME_MENU_INCREASE_AMOUNT", 1.0),
            ("GAME_MENU_INCREASE_SLIDER", 1.0),
            ("DOCUMENT_PAGE_PREV", 1.0),
            ("MAP_MENU_RIGHT", 1.0),
            ("SHOP_SELL", 1.0),
            ("GAME_MENU_RIGHT_ALT", 1.0),
            ("HUD_CARD_NEXT", 1.0),
        ],
        "menu_accept" => &[
            ("FRONTEND_ACCEPT", 1.0),
            ("GAME_MENU_ACCEPT", 1.0),
            ("FRONTEND_RDOWN", 1.0),
            ("SKIP_CUTSCENE", 1.0),
            ("MAP_MENU_ACCEPT", 1.0),
            ("FEED_MESSAGE_ACCEPT", 1.0),
            ("PHONE_NOTIFICATION_ACCEPT", 1.0),
        ],
        "menu_back" => &[
            ("FRONTEND_CANCEL", 1.0),
            ("GAME_MENU_CANCEL", 1.0),
            ("FRONTEND_RRIGHT", 1.0),
            ("CELLPHONE_CANCEL", 1.0),
            ("MAP_MENU_CANCEL", 1.0),
            ("SHOP_BOUNTY", 1.0),
            ("FEED_MESSAGE_BACK", 1.0),
            ("PHONE_NOTIFICATION_REJECT", 1.0),
        ],
        "pause" => &[("FRONTEND_PAUSE", 1.0)],
        "menu_tab_prev" => &[
            ("FRONTEND_LB", 1.0),
            ("GAME_MENU_TAB_LEFT", 1.0),
            ("GAME_MENU_TAB_LEFT_ALT", 1.0),
        ],
        "menu_tab_next" => &[
            ("FRONTEND_RB", 1.0),
            ("GAME_MENU_TAB_RIGHT", 1.0),
            ("FRONTEND_SOCIAL_CLUB_SECONDARY", 1.0),
            ("GAME_MENU_TAB_RIGHT_ALT", 1.0),
        ],
        "menu_subtab_prev" => &[
            ("FRONTEND_LT", 1.0),
            ("GAME_MENU_TAB_LEFT_SECONDARY", 1.0),
        ],
        "menu_subtab_next" => &[
            ("FRONTEND_RT", 1.0),
            ("GAME_MENU_TAB_RIGHT_SECONDARY", 1.0),
            ("SHOP_CHANGE_CURRENCY", 1.0),
        ],
        "menu_option" => &[
            ("FRONTEND_X", 1.0),
            ("FRONTEND_RLEFT", 1.0),
            ("GAME_MENU_OPTION", 1.0),
            ("FRONTEND_PHOTO_MODE", 1.0),
            ("MAP_MENU_OPTION", 1.0),
            ("SHOP_SPECIAL", 1.0),
            ("FEED_MESSAGE_X", 1.0),
            ("POI_CARD_SWAP", 1.0),
        ],
        "menu_extra_option" => &[
            ("FRONTEND_RUP", 1.0),
            ("FRONTEND_Y", 1.0),
            ("GAME_MENU_EXTRA_OPTION", 1.0),
            ("MAP_MENU_EXTRA_OPTION", 1.0),
            ("MAP_POI", 1.0),
            ("POI_CARD_CONTEXTUAL", 1.0),
            ("SHOP_BUY", 1.0),
            ("FEED_MESSAGE_Y", 1.0),
        ],
        "menu_delete" => &[("FRONTEND_DELETE", 1.0)],
        "menu_scroll_up" => &[
            ("FRONTEND_UP", 1.0),
            ("GAME_MENU_UP", 1.0),
            ("HUD_QUICK_SELECT_STICK_UP", 1.0),
        ],
        "menu_scroll_down" => &[
            ("FRONTEND_DOWN", 1.0),
            ("GAME_MENU_DOWN", 1.0),
            ("HUD_QUICK_SELECT_STICK_DOWN", 1.0),
        ],
        // Menus & UI: Map
        "map_marker" => &[("FRONTEND_X", 1.0)],
        "map_recenter" => &[
            ("FRONTEND_LS", 1.0),
            ("GAME_MENU_LS", 1.0),
            ("MAP_MENU_LS", 1.0),
        ],
        "map_2d_view" => &[
            ("FRONTEND_RS", 1.0),
            ("GAME_MENU_RS", 1.0),
            ("MAP_MENU_RS", 1.0),
            ("HUD_STATS_PAGE_NEXT", 1.0),
        ],
        "map_select" => &[
            ("FRONTEND_SOCIAL_CLUB", 1.0),
            ("FRONTEND_SELECT", 1.0),
            ("GAME_MENU_SELECT", 1.0),
            ("MAP_MENU_SELECT", 1.0),
            ("FEED_INTERACT", 1.0),
        ],
        "map_tab_prev" => &[("FRONTEND_LB", 1.0), ("GAME_MENU_TAB_LEFT", 1.0)],
        "map_tab_next" => &[("FRONTEND_RB", 1.0), ("GAME_MENU_TAB_RIGHT", 1.0)],
        // Menus & UI: Weapon Wheel
        "wheel_prev_item" => &[
            ("HUD_QUICK_SELECT_PREV_ITEM", 1.0),
            ("RADIAL_MENU_SLOT_NAV_PREV", 1.0),
            ("HUD_QUICK_SELECT_AUDIO_TRACK_REVERSE", 1.0),
        ],
        "wheel_next_item" => &[
            ("HUD_QUICK_SELECT_NEXT_ITEM", 1.0),
            ("RADIAL_MENU_SLOT_NAV_NEXT", 1.0),
            ("HUD_QUICK_SELECT_AUDIO_TRACK_SKIP", 1.0),
        ],
        "wheel_equip" => &[
            ("HUD_QUICK_SELECT_QUICK_USE_RDOWN", 1.0),
            ("HUD_QUICK_SELECT_ENTER_MODIFY_MODE", 1.0),
            ("RADIAL_MENU_SHORTCUT_RDOWN", 1.0),
            ("HUD_QUICK_SELECT_CHANGE_AMMO", 1.0),
        ],
        "wheel_pills" => &[
            ("HUD_QUICK_SELECT_QUICK_USE_PRIMARY", 1.0),
            ("HUD_QUICK_SELECT_TOGGLE_SUPPRESSOR", 1.0),
            ("RADIAL_MENU_SHORTCUT_RLEFT", 1.0),
            ("HUD_QUICK_SELECT_STOW_TARGET", 1.0),
        ],
        "wheel_adrenaline" => &[
            ("HUD_QUICK_SELECT_QUICK_USE_SECONDARY", 1.0),
            ("RADIAL_MENU_SHORTCUT_RUP", 1.0),
            ("HUD_QUICK_SELECT_AUDIO_VOLUME_CYCLE", 1.0),
        ],
        "wheel_next_page" => &[
            ("HUD_QUICK_SELECT_NEXT_WHEEL", 1.0),
            ("HUD_QUICK_SELECT_AUDIO_VOLUME_INCREASE", 1.0),
        ],
        "wheel_drop" => &[
            ("RADIAL_MENU_SHORTCUT_RRIGHT", 1.0),
            ("HUD_QUICK_SELECT_QUICK_USE_RRIGHT", 1.0),
            ("HUD_QUICK_SELECT_EXIT_MODIFY_MODE", 1.0),
            ("HUD_QUICK_SELECT_DROP_TARGET", 1.0),
            ("HUD_QUICK_SELECT_DROP_TARGET_LOOT", 1.0),
        ],
        // truekeys [wheel] LShift = HUD_QUICK_SELECT_TOGGLE_STATS only; the
        // audio play/pause and stats-alt actions are on C ([wheel] C), which
        // falsekeys already presses through look_behind / map_recenter (0x43).
        "wheel_stats" => &[("HUD_QUICK_SELECT_TOGGLE_STATS", 1.0)],
        "wheel_tray_left" => &[("HUD_QUICK_SELECT_TRAY_LEFT", 1.0)],
        "wheel_tray_right" => &[("HUD_QUICK_SELECT_TRAY_RIGHT", 1.0)],
        "wheel_up" => &[
            ("HUD_QUICK_SELECT_TOGGLE_FLASHLIGHT", 1.0),
            ("HUD_QUICK_SELECT_AUDIO_UP", 1.0),
        ],
        "wheel_down" => &[("HUD_QUICK_SELECT_AUDIO_DOWN", 1.0)],
        // Menus & UI: Radio
        "radio_prev" => &[
            ("HUD_QUICK_SELECT_AUDIO_SELECTION_PREV", 1.0),
            ("HUD_QUICK_SELECT_STICK_UP", 1.0),
        ],
        "radio_next" => &[
            ("HUD_QUICK_SELECT_AUDIO_SELECTION_NEXT", 1.0),
            ("HUD_QUICK_SELECT_STICK_DOWN", 1.0),
        ],
        "radio_toggle" => &[("HUD_QUICK_SELECT_QUICK_USE_RDOWN", 1.0)],
        "radio_episodes" => &[("HUD_QUICK_SELECT_QUICK_USE_PRIMARY", 1.0)],
        // Menus & UI: Lockpicking Minigames
        "lockpick_up" => &[("LOCKPICK_LEFT_UD", -1.0), ("SNAPGUN_UD", -1.0)],
        "lockpick_down" => &[("LOCKPICK_LEFT_UD", 1.0), ("SNAPGUN_UD", 1.0)],
        "lockpick_left" => &[("LOCKPICK_LEFT_LR", -1.0), ("SNAPGUN_LR", -1.0)],
        "lockpick_right" => &[("LOCKPICK_LEFT_LR", 1.0), ("SNAPGUN_LR", 1.0)],
        "lockpick_stick_click" => &[("LOCKPICK_L3", 1.0)],
        "lockpick_right_stick_click" => &[("LOCKPICK_R3", 1.0)],
        "lockpick_abort" => &[("VEH_ABORT", 1.0)],
        "lockpick_trigger" => &[("SNAPGUN_UD", 1.0)],
        _ => &[],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actions::ACTIONS;

    #[test]
    fn every_action_id_has_a_known_lookup() {
        // Unmapped ids return an empty list; this test makes sure we do not
        // panic and that the core movement, combat and vehicle ids are mapped.
        for action in ACTIONS {
            let list = targets(action.id, action.default_keys.first().copied().unwrap_or(""));
            for &(name, value) in list {
                assert!(!name.is_empty());
                assert!(!name.starts_with("INPUT_"), "{name} should have no INPUT_ prefix");
                assert!(value.is_finite());
            }
        }
        assert!(!targets("move_forward", "W").is_empty());
        assert!(!targets("attack", "Left Click").is_empty());
        assert!(!targets("veh_accelerate", "W").is_empty());
        assert!(!targets("jump", "Space").is_empty());
    }

    #[test]
    fn bike_lean_keys_go_opposite_ways() {
        let up = targets("bike_lean", "Num 8");
        let down = targets("bike_lean", "Num 5");
        assert!(up.iter().all(|&(_, v)| v < 0.0));
        assert!(down.iter().all(|&(_, v)| v > 0.0));
        assert!(!up.is_empty() && up.len() == down.len());
    }
}
