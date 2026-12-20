//! Turns the active profile into game action values once per game frame.
//!
//! Ported from the core of truekeys' per-frame step
//! (`crates/controls/src/lib.rs`): read the game's keyboard table and the
//! mouse buttons, look each held key up in the active bindings, add up the
//! values per game action and publish them to the hooks. truekeys' camera,
//! menus, weapon equip, pressure meter and minigame handling are not part of
//! this step. truekeys is GPL-3.0 and credited in NOTICE.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::atomic::{AtomicI32, AtomicIsize, Ordering};
use std::sync::Mutex;

use falsekeys_controls::actions::ACTIONS as KEY_ACTIONS;
use falsekeys_controls::game_actions;
use falsekeys_controls::input as bindings;
use falsekeys_controls::keymap;
use falsekeys_controls::settings::Settings;

use crate::camera;
use crate::game;
use crate::hooks;
use crate::log;
use crate::map;
use crate::native;
use crate::win::{self, Hwnd};

/// The game's keyboard table: two 256-byte buffers indexed by virtual-key
/// code (0x80 = down) and the index of the current one (truekeys host keys.rs).
const KEYBOARD_STATE: usize = 0x09AB_17E8;
const KEYBOARD_CURRENT: usize = 0x09AB_1AE8;
/// The game's action table (action index -> name hash, truekeys action table).
const ACTION_HASH_TABLE: usize = 0x0619_1240;
const KEY_DOWN: u8 = 0x80;
/// How long one mouse-wheel notch holds its key, and the gap before the next.
const WHEEL_MS: u64 = 120;
const WHEEL_GAP_MS: u64 = 130;
/// World map controls (truekeys' stock values): keyboard pan speed (screen
/// pixels per second), how far a left drag moves before it pans instead of
/// clicking, and how long a map click holds its accept tap.
const MAP_PAN_SPEED: f32 = 300.0;
const MAP_CLICK_SLOP: i32 = 30;
const MAP_CLICK_MS: u64 = 120;
/// A Settings arrow or slider step holds its native Left / Right key this
/// long, then waits this gap before the next step (truekeys values).
const LR_HOLD_MS: u64 = 90;
const LR_GAP_MS: u64 = 55;
/// The game actions truekeys binds as native keys on foot (its `[native]`
/// section: the on-foot keys, the F16 to F23 keys and the extra actions of
/// each on-foot pad button), with the key code each native mapping list holds
/// and an optional second key (0: the same key; focus mode holds two keys, as
/// the pad's L3 + R3). The actions share a key the way truekeys' section
/// does: the key truekeys binds them to (Space, F, Mouse1, ...) or one of its
/// spare keys (F17 to F24). falsekeys queues the key edges in the game's own
/// input queue, so no physical key has to carry them. TOGGLE_HOLSTER is on its
/// own spare key (F24) because falsekeys' holster key is not the wheel key.
const NATIVE_FOOT_KEYS: &[(&str, u16, u16)] = &[
    // Space: jump
    ("JUMP", 0x20, 0),
    ("DIVE_ASCEND", 0x20, 0),
    ("PARACHUTE_DEPLOY", 0x20, 0),
    ("PARACHUTE_SMOKE", 0x20, 0),
    ("COVER_TRANSITION", 0x20, 0),
    ("MELEE_BLOCK", 0x20, 0),
    ("MELEE_COUNTER", 0x20, 0),
    ("SKIP_SEQUENCE", 0x20, 0),
    ("CONTEXT_A", 0x20, 0),
    ("THROWABLE_DECREASE_THROW_SPEED", 0x20, 0),
    ("PICKUP_CARRIABLE", 0x20, 0),
    ("REVIVE", 0x20, 0),
    ("CATCH", 0x20, 0),
    ("CONTEXT_ACTION_ALT", 0x20, 0),
    // Left Ctrl: crouch
    ("DUCK", 0xA2, 0),
    ("DIVE", 0xA2, 0),
    ("CONTEXT_B", 0xA2, 0),
    ("CONTEXT_ACTION", 0xA2, 0),
    ("PING_REMOVE_OBJECTIVE", 0xA2, 0),
    ("THROWABLE_ACTION", 0xA2, 0),
    // Backspace: rest
    ("DYNAMIC_REST_SCENARIO", 0x08, 0),
    // Left Shift: sprint (and bicycle sprint)
    ("SPRINT", 0xA0, 0),
    ("VEH_PUSHBIKE_SPRINT_ALT", 0xA0, 0),
    // F: enter vehicle, quick swap, parachute detach, and the negative reply
    // (taunt) while locked on to a person
    ("ENTER", 0x46, 0),
    ("QUICK_SWAP_WEAPON", 0x46, 0),
    ("PARACHUTE_DETACH", 0x46, 0),
    ("INTERACT_LOCKON_NEG", 0x46, 0),
    ("INTERACT_NEG", 0x46, 0),
    // E: interact, and the positive reply (greet) while locked on to a person
    ("INTERACT_LOCKON_POS", 0x45, 0),
    ("INTERACT_POS", 0x45, 0),
    // Q: cover
    ("COVER", 0x51, 0),
    ("COVER_AIM", 0x51, 0),
    ("SPECIAL_ABILITY_ACTION", 0x51, 0),
    ("PARACHUTE_BRAKE_LEFT", 0x51, 0),
    // R: reload, melee fire / grapple, throw cancel
    ("RELOAD", 0x52, 0),
    ("MELEE_FIRE", 0x52, 0),
    ("MELEE_FIRE_HOLD_ON", 0x52, 0),
    ("MELEE_GRAPPLE", 0x52, 0),
    ("MELEE_GRAPPLE_HOLD_ON", 0x52, 0),
    ("MELEE_GRAPPLE_AUTO_GRAB", 0x52, 0),
    ("MELEE_GRAPPLE_RELEASE", 0x52, 0),
    ("THROW_CANCEL", 0x52, 0),
    ("CONTEXT_X", 0x52, 0),
    // Tab: weapon wheel
    ("OPEN_WHEEL_MENU", 0x09, 0),
    ("ID_34B", 0x09, 0),
    ("PREV_CAMERA", 0x09, 0),
    ("PARACHUTE_TOGGLE_HOLSTER", 0x09, 0),
    // F24 (own spare key): holster
    ("TOGGLE_HOLSTER", 0x87, 0),
    // G: quick throw
    ("QUICK_THROW", 0x47, 0),
    ("QUICK_THROW_AIM", 0x47, 0),
    // T: detonate
    ("DETONATE", 0x54, 0),
    // B: ping
    ("PING", 0x42, 0),
    // N: phone
    ("PHONE", 0x4E, 0),
    // Z: radar
    ("SELECT_RADAR_MODE", 0x5A, 0),
    ("MAINTAIN_RADAR_MODE", 0x5A, 0),
    ("REVEAL_HUD", 0x5A, 0),
    // C: look behind
    ("LOOK_BEHIND", 0x43, 0),
    // M: map
    ("MAP", 0x4D, 0),
    ("MULTIPLAYER_INFO", 0x4D, 0),
    ("PLAYER_TASKLOG", 0x4D, 0),
    ("REGULAR_RADAR", 0x4D, 0),
    ("SCRIPT_SELECT", 0x4D, 0),
    // Left mouse button: attack / draw
    ("ATTACK", 0x01, 0),
    ("DRAW_WEAPON", 0x01, 0),
    // Right mouse button: aim
    ("AIM", 0x02, 0),
    ("INTERACT_LOCKON", 0x02, 0),
    ("MELEE_STRAFE", 0x02, 0),
    // F16: switch shoulder
    ("SWITCH_SHOULDER", 0x7F, 0),
    // F17 / F18: scope and binocular zoom
    ("SNIPER_ZOOM_IN_SECONDARY", 0x80, 0),
    ("SNIPER_ZOOM_OUT_SECONDARY", 0x81, 0),
    // F19: aim down the sight
    ("ACCURATE_AIM", 0x82, 0),
    // F20: next camera
    ("NEXT_CAMERA", 0x83, 0),
    // F21: pickup
    ("PICKUP", 0x84, 0),
    // F22: interact / loot / talk / carry
    ("CONTEXT", 0x85, 0),
    ("CONTEXT_Y", 0x85, 0),
    ("LOOT", 0x85, 0),
    ("TALK", 0x85, 0),
    ("INTERACT_LOCKON_Y", 0x85, 0),
    ("PARACHUTE_BRAKE_RIGHT", 0x85, 0),
    // F23: the punches and grapple attacks
    ("MELEE_ATTACK", 0x86, 0),
    ("MELEE_ATTACK_HOLD_ON", 0x86, 0),
    ("MELEE_ATTACK_LIGHT", 0x86, 0),
    ("MELEE_ATTACK_HEAVY", 0x86, 0),
    ("MELEE_ATTACK_COMBO", 0x86, 0),
    ("MELEE_GRAPPLE_ATTACK", 0x86, 0),
    ("MELEE_GRAPPLE_ATTACK_HOLD_ON", 0x86, 0),
    ("MELEE_GRAPPLE_ATTACK_LIGHT", 0x86, 0),
    ("MELEE_GRAPPLE_ATTACK_HEAVY", 0x86, 0),
    // Right / Up / Down arrow: the rest of the pad's D-pad on foot
    ("OPEN_PHOTO_MODE", 0x27, 0),
    ("SHOW_SWITCH_CHARACTER", 0x27, 0),
    ("TAG_TARGET", 0x27, 0),
    ("SWITCH_FIRING_MODE", 0x27, 0),
    ("WEAPON_SPECIAL_TWO", 0x27, 0),
    ("QUICK_USE_ITEM", 0x27, 0),
    ("OPEN_POCKET_MENU", 0x27, 0),
    ("PHONE_RESPOND", 0x26, 0),
    ("PHONE_CAMERA_TAP", 0x26, 0),
    ("TOGGLE_WEAPON_SCOPE", 0x26, 0),
    ("WEAPON_SPECIAL", 0x26, 0),
    ("INTERACT_OPTION1", 0x26, 0),
    ("SCRIPT_PAD_UP", 0x26, 0),
    ("DROP_WEAPON", 0x28, 0),
    ("CINEMATIC_CAM_EXIT", 0x28, 0),
    ("INTERACT_OPTION2", 0x28, 0),
    ("SCRIPT_PAD_DOWN", 0x28, 0),
    // Focus mode: Caps Lock and F14 held together (the pad's L3 + R3)
    ("SPECIAL_ABILITY", 0x14, 0x7D),
];

/// Native menu actions: only while a menu, the map, a shop or the phone has the
/// player's pad (truekeys' `[native]` menu block); FRONTEND_PAUSE and
/// FEED_MESSAGE_START work in every state.
const NATIVE_MENU_KEYS: &[(&str, u16, u16)] = &[
    // --- Menus, map and shop: truekeys' [native] menu block (the manual lines
    // and the generated [menu] lines), one key per action as there.
    // W / S / A / D: the menu's left stick
    ("GAME_MENU_STICK_UP", 0x57, 0),
    ("FRONTEND_NAV_UP", 0x57, 0),
    ("GAME_MENU_STICK_DOWN", 0x53, 0),
    ("FRONTEND_NAV_DOWN", 0x53, 0),
    ("GAME_MENU_STICK_LEFT", 0x41, 0),
    ("FRONTEND_NAV_LEFT", 0x41, 0),
    ("SHOP_MENU_STICK_LEFT", 0x41, 0),
    ("SHOP_MENU_LEFT", 0x41, 0),
    ("GAME_MENU_STICK_RIGHT", 0x44, 0),
    ("FRONTEND_NAV_RIGHT", 0x44, 0),
    ("SHOP_MENU_STICK_RIGHT", 0x44, 0),
    ("SHOP_MENU_RIGHT", 0x44, 0),
    // Esc: pause menu and feed message; Space: accept; Left Ctrl: back
    ("FRONTEND_PAUSE", 0x1B, 0),
    ("FEED_MESSAGE_START", 0x1B, 0),
    ("FRONTEND_ACCEPT", 0x20, 0),
    ("GAME_MENU_ACCEPT", 0x20, 0),
    ("FRONTEND_RDOWN", 0x20, 0),
    ("SKIP_CUTSCENE", 0x20, 0),
    ("MAP_MENU_ACCEPT", 0x20, 0),
    ("FEED_MESSAGE_ACCEPT", 0x20, 0),
    ("PHONE_NOTIFICATION_ACCEPT", 0x20, 0),
    ("FRONTEND_CANCEL", 0xA2, 0),
    ("GAME_MENU_CANCEL", 0xA2, 0),
    ("FRONTEND_RRIGHT", 0xA2, 0),
    ("MAP_MENU_CANCEL", 0xA2, 0),
    ("SHOP_BOUNTY", 0xA2, 0),
    ("FEED_MESSAGE_BACK", 0xA2, 0),
    ("PHONE_NOTIFICATION_REJECT", 0xA2, 0),
    // F13: LB (tab left); E: RB (tab right); R: X (option); Delete
    ("FRONTEND_LB", 0x7C, 0),
    ("GAME_MENU_TAB_LEFT", 0x7C, 0),
    ("GAME_MENU_TAB_LEFT_ALT", 0x7C, 0),
    ("FRONTEND_RB", 0x45, 0),
    ("GAME_MENU_TAB_RIGHT", 0x45, 0),
    ("FRONTEND_SOCIAL_CLUB_SECONDARY", 0x45, 0),
    ("GAME_MENU_TAB_RIGHT_ALT", 0x45, 0),
    ("FRONTEND_X", 0x52, 0),
    ("FRONTEND_RLEFT", 0x52, 0),
    ("GAME_MENU_OPTION", 0x52, 0),
    ("FRONTEND_PHOTO_MODE", 0x52, 0),
    ("MAP_MENU_OPTION", 0x52, 0),
    ("SHOP_SPECIAL", 0x52, 0),
    ("FEED_MESSAGE_X", 0x52, 0),
    ("POI_CARD_SWAP", 0x52, 0),
    ("FRONTEND_DELETE", 0x2E, 0),
    // Arrow keys: the menu items, map navigation and amount sliders
    ("FRONTEND_UP", 0x26, 0),
    ("FRONTEND_MAP_NAV_UP", 0x26, 0),
    ("GAME_MENU_UP", 0x26, 0),
    ("GAME_MENU_UP_ALT", 0x26, 0),
    ("FRONTEND_DOWN", 0x28, 0),
    ("FRONTEND_MAP_NAV_DOWN", 0x28, 0),
    ("GAME_MENU_DOWN", 0x28, 0),
    ("GAME_MENU_DOWN_ALT", 0x28, 0),
    ("FRONTEND_LEFT", 0x25, 0),
    ("FRONTEND_LEADERBOARD", 0x25, 0),
    ("FRONTEND_MAP_NAV_LEFT", 0x25, 0),
    ("GAME_MENU_LEFT", 0x25, 0),
    ("GAME_MENU_DECREASE_AMOUNT", 0x25, 0),
    ("GAME_MENU_DECREASE_SLIDER", 0x25, 0),
    ("DOCUMENT_PAGE_NEXT", 0x25, 0),
    ("MAP_MENU_LEFT", 0x25, 0),
    ("GAME_MENU_LEFT_ALT", 0x25, 0),
    ("FRONTEND_RIGHT", 0x27, 0),
    ("FRONTEND_MAP_NAV_RIGHT", 0x27, 0),
    ("GAME_MENU_RIGHT", 0x27, 0),
    ("GAME_MENU_INCREASE_AMOUNT", 0x27, 0),
    ("GAME_MENU_INCREASE_SLIDER", 0x27, 0),
    ("DOCUMENT_PAGE_PREV", 0x27, 0),
    ("MAP_MENU_RIGHT", 0x27, 0),
    ("SHOP_SELL", 0x27, 0),
    ("GAME_MENU_RIGHT_ALT", 0x27, 0),
    ("HUD_CARD_NEXT", 0x27, 0),
    // Y: the pad's Y (extra option, POI, buy, feed message)
    ("FRONTEND_RUP", 0x59, 0),
    ("FRONTEND_Y", 0x59, 0),
    ("GAME_MENU_EXTRA_OPTION", 0x59, 0),
    ("MAP_MENU_EXTRA_OPTION", 0x59, 0),
    ("MAP_POI", 0x59, 0),
    ("POI_CARD_CONTEXTUAL", 0x59, 0),
    ("SHOP_BUY", 0x59, 0),
    ("FEED_MESSAGE_Y", 0x59, 0),
    // Page Up / Page Down: the secondary tabs and the shop's currency
    ("FRONTEND_LT", 0x21, 0),
    ("GAME_MENU_TAB_LEFT_SECONDARY", 0x21, 0),
    ("FRONTEND_RT", 0x22, 0),
    ("GAME_MENU_TAB_RIGHT_SECONDARY", 0x22, 0),
    ("SHOP_CHANGE_CURRENCY", 0x22, 0),
    // Stick clicks, map view and the map / social club keys
    ("FRONTEND_LS", 0x43, 0),
    ("GAME_MENU_LS", 0x43, 0),
    ("MAP_MENU_LS", 0x43, 0),
    ("FRONTEND_RS", 0x56, 0),
    ("GAME_MENU_RS", 0x56, 0),
    ("MAP_MENU_RS", 0x56, 0),
    ("HUD_STATS_PAGE_NEXT", 0x56, 0),
    ("FRONTEND_SOCIAL_CLUB", 0x4D, 0),
    ("FRONTEND_SELECT", 0x4D, 0),
    ("GAME_MENU_SELECT", 0x4D, 0),
    ("MAP_MENU_SELECT", 0x4D, 0),
    ("FEED_INTERACT", 0x4D, 0),
];

/// Native weapon wheel actions: only while the wheel is held open.
const NATIVE_WHEEL_KEYS: &[(&str, u16, u16)] = &[
    // --- Weapon wheel page: truekeys' generated [wheel] lines
    ("RADIAL_MENU_SLOT_NAV_NEXT", 0x45, 0),
    ("HUD_QUICK_SELECT_AUDIO_TRACK_SKIP", 0x45, 0),
    ("RADIAL_MENU_SLOT_NAV_PREV", 0x51, 0),
    ("HUD_QUICK_SELECT_AUDIO_TRACK_REVERSE", 0x51, 0),
    ("RADIAL_MENU_SHORTCUT_RUP", 0x46, 0),
    ("HUD_QUICK_SELECT_AUDIO_VOLUME_CYCLE", 0x46, 0),
    ("RADIAL_MENU_SHORTCUT_RDOWN", 0x01, 0),
    ("HUD_QUICK_SELECT_ENTER_MODIFY_MODE", 0x01, 0),
    ("HUD_QUICK_SELECT_CHANGE_AMMO", 0x01, 0),
    ("RADIAL_MENU_SHORTCUT_RLEFT", 0x52, 0),
    ("HUD_QUICK_SELECT_STOW_TARGET", 0x52, 0),
    ("RADIAL_MENU_SHORTCUT_RRIGHT", 0xA2, 0),
    ("HUD_QUICK_SELECT_QUICK_USE_RRIGHT", 0xA2, 0),
    ("HUD_QUICK_SELECT_EXIT_MODIFY_MODE", 0xA2, 0),
    ("HUD_QUICK_SELECT_DROP_TARGET", 0xA2, 0),
    ("HUD_QUICK_SELECT_DROP_TARGET_LOOT", 0xA2, 0),
    ("HUD_QUICK_SELECT_AUDIO_VOLUME_INCREASE", 0x02, 0),
    ("HUD_QUICK_SELECT_TOGGLE_FLASHLIGHT", 0x26, 0),
    ("HUD_QUICK_SELECT_AUDIO_UP", 0x26, 0),
    ("HUD_QUICK_SELECT_TOGGLE_STATS", 0xA0, 0),
    ("HUD_QUICK_SELECT_TRAY_LEFT", 0x25, 0),
    ("HUD_QUICK_SELECT_TRAY_RIGHT", 0x27, 0),
    ("HUD_QUICK_SELECT_AUDIO_DOWN", 0x28, 0),
    ("HUD_QUICK_SELECT_AUDIO_PLAY_PAUSE", 0x43, 0),
    ("HUD_QUICK_SELECT_TOGGLE_STATS_ALT", 0x43, 0),
    ("HUD_QUICK_SELECT_AUDIO_VOLUME_DECREASE", 0x09, 0),
];

// --- Game state: native actions belong to the state the game is in ---------

/// Context bits of a native action: when the game reads its native key.
const CTX_FOOT: u8 = 1;
const CTX_MENU: u8 = 2;
const CTX_WHEEL: u8 = 4;
const CTX_ANY: u8 = CTX_FOOT | CTX_MENU | CTX_WHEEL;
/// Aim layer (truekeys' [aim] section): SWITCH_SHOULDER only applies while
/// the aim key is held; TOGGLE_HOLSTER does not apply while it is held.
const CTX_AIM: u8 = 8;
const CTX_NO_AIM: u8 = 16;

/// Whether a native action of context `ctx` belongs to the current game state.
/// The foot keys are the gameplay keys (on foot and in vehicles); the menu keys
/// apply while the game holds the player's gameplay pad (menus, map, shops) or
/// the phone is open; the wheel keys apply while the wheel is held open. The
/// pause and feed-message keys work in every state, as truekeys' do.
fn native_allowed(ctx: u8, in_menu: bool, phone_on: bool, wheel_open: bool, aiming: bool) -> bool {
    if in_menu {
        return ctx & CTX_MENU != 0;
    }
    let aim_ok = if aiming {
        ctx & CTX_NO_AIM == 0
    } else {
        ctx & CTX_AIM == 0
    };
    let overlay = if phone_on { CTX_MENU } else { 0 } | if wheel_open { CTX_WHEEL } else { 0 };
    aim_ok && ctx & (CTX_FOOT | overlay) != 0
}

/// The local player pointer and the game's "gameplay pad of ped" lookup
/// (truekeys' state check): when the player no longer holds the gameplay pad,
/// a menu, the map, a shop, a cutscene or the loading screen has it.
const LOCAL_PLAYER: usize = 0x0AB5_6E38;
const GAMEPLAY_PAD_OF_PED: usize = 0x0507_18B0;

/// Whether the game is in a menu: the player does not hold the gameplay pad.
fn in_menu(base: usize) -> bool {
    let Some(bytes) = game::read_bytes::<8>(base + LOCAL_PLAYER) else {
        return true;
    };
    let player = usize::from_le_bytes(bytes) as *const u8;
    if player.is_null() {
        return true;
    }
    unsafe {
        let gameplay_pad: unsafe extern "system" fn(*const u8, u8) -> *const u8 =
            core::mem::transmute(base + GAMEPLAY_PAD_OF_PED);
        gameplay_pad(player, 1) as usize != base + hooks::PAD_ONE
    }
}

/// The cellphone HUD visibility (truekeys phone_hud.rs on the supported
/// build): the phone opens on foot or in a vehicle while the player keeps the
/// gameplay pad, so the menu keys must keep working while it is visible.
const HUD_MANAGER: usize = 0x0999_ABD8;
const CELLPHONE_COMPONENT: u32 = 0xC44A_10D7;
const STANDARD_STATE: usize = 0x04DF_8430;

fn phone_open(base: usize) -> bool {
    fn ptr(at: usize) -> bool {
        at >= 0x1_0000 && (at as u64 >> 47) == 0 && at % 4 == 0
    }
    fn r8(at: usize) -> Option<u8> {
        game::read_bytes::<1>(at).map(|b| b[0])
    }
    fn r16(at: usize) -> Option<u16> {
        game::read_bytes::<2>(at).map(u16::from_le_bytes)
    }
    fn r32(at: usize) -> Option<u32> {
        game::read_bytes::<4>(at).map(u32::from_le_bytes)
    }
    fn r64(at: usize) -> Option<usize> {
        game::read_bytes::<8>(at).map(|b| u64::from_le_bytes(b) as usize)
    }
    let Some(manager) = r64(base + HUD_MANAGER) else {
        return false;
    };
    if !ptr(manager) {
        return false;
    }
    let (Some(entries), Some(count)) = (r64(manager + 0x20), r16(manager + 0x28).map(usize::from))
    else {
        return false;
    };
    if !ptr(entries) || !(1..=4096).contains(&count) {
        return false;
    }
    // The manager sorts its 16-byte entries by component hash.
    let (mut first, mut end) = (0usize, count);
    while first < end {
        let middle = first + (end - first) / 2;
        let entry = entries + middle * 16;
        let Some(hash) = r32(entry) else {
            return false;
        };
        if hash < CELLPHONE_COMPONENT {
            first = middle + 1;
        } else if hash > CELLPHONE_COMPONENT {
            end = middle;
        } else {
            let Some(component) = r64(entry + 8) else {
                return false;
            };
            if !ptr(component) {
                return false;
            }
            let Some(vtable) = r64(component) else {
                return false;
            };
            if !ptr(vtable) || r64(vtable + 0x28) != Some(base + STANDARD_STATE) {
                return false;
            }
            let Some(flags) = r32(component + 0x34) else {
                return false;
            };
            return r8(component + 0x3A) == Some(2)
                && r16(component + 0x38) == Some(0)
                && flags & 3 != 1;
        }
    }
    false
}

/// Native actions whose prompts listen on the pad's Y button itself: while any
/// of them is wanted, the pad-Y source (0x3004, pad device 1) is held in the
/// game's input queue too.
const PAD_Y_ACTIONS: [&str; 6] = [
    "ENTER",
    "CONTEXT",
    "CONTEXT_Y",
    "LOOT",
    "TALK",
    "INTERACT_LOCKON_Y",
];

struct CompiledBinding {
    code: u16,
    action_id: &'static str,
    targets: Vec<(usize, f32)>,
}

struct InputState {
    hashes: Vec<u32>,
    bindings: Vec<CompiledBinding>,
    native_want: BTreeMap<usize, (u16, u16, u8)>,
    /// The actions that watch the pad's Y button (the game's "Y OPEN" style
    /// prompts): while any of them is wanted, the pad's Y button is held in
    /// the input queue too.
    pad_y_actions: Vec<usize>,
    /// The lock-on replies the interact key also carries on F22 (TALK,
    /// INTERACT_LOCKON_Y): not sent while locking on (right mouse held), or
    /// the game answers them too (the middle finger).
    lockon_extra: Vec<usize>,
    native: native::Native,
    last: BTreeMap<usize, f32>,
    hist: BTreeMap<usize, Vec<(f32, u32)>>,
    wheel_queue: i32,
    wheel_until: [u64; 2],
    wheel_next: u64,
    /// Whether the player's gameplay pad was away (menu, map, shop, loading).
    in_menu: bool,
    /// Whether the cellphone HUD was visible (its keys work beside gameplay).
    phone_on: bool,
    /// Whether the world map was open and drawn (the mouse and keys control the map).
    on_map: bool,
    /// The active profile's movement keys (up, down, left, right) that pan the map.
    map_pan_keys: [Option<u16>; 4],
    /// The keyboard pan in progress: (x, y direction, start ms).
    map_pan_run: Option<(i32, i32, u64)>,
    /// When the map step last ran (ms).
    map_step_ms: u64,
    /// Whether the left button was held on the map, how far it moved and
    /// whether it became a drag.
    map_button: bool,
    map_moved: i32,
    map_dragging: bool,
    /// The mouse point in the game window's client area: (x, y share, width,
    /// height in pixels).
    map_cursor_last: Option<(f32, f32, f32, f32)>,
    /// Until when a map click holds the menu accept tap (ms; 0: none).
    map_click_until: u64,
    /// The game action ids a map click taps (the menu accept targets).
    map_click_targets: Vec<usize>,
    /// The mouse settings' menu hover switch.
    menu_hover: bool,
    /// Whether the menu hover was working on the last frame.
    menu_hover_on: bool,
    /// Left / right steps for the Settings controls, and the next step time.
    lr_queue: i32,
    lr_next: u64,
    /// The native Left / Right key being held for a Settings step (code, until ms).
    lr_tap: Option<(u16, u64)>,
    /// The last pointer position inside the game window (share of the client area).
    menu_pointer: (f32, f32),
    /// The weapon wheel's game action ids for the pointer's x / y axes.
    wheel_x_ids: [Option<usize>; 2],
    wheel_y_ids: [Option<usize>; 2],
    /// The lockpick minigame stick actions (left, right, single and snap gun).
    mg_ids: [Option<usize>; 8],
    /// The mouse pointer scale for the wheel and minigames (mouse sensitivity).
    pointer_sensitivity: f32,
    /// The wheel pointer and whether the wheel was open last frame.
    wheel_ptr: (f32, f32),
    wheel_was_open: bool,
    /// The minigame pointer and whether a lockpick minigame was open last frame.
    mg_ptr: (f32, f32),
    mg_was: bool,
}

static STATE: Mutex<Option<InputState>> = Mutex::new(None);
static PENDING: Mutex<Option<Settings>> = Mutex::new(None);
static LAST_START_LOG: Mutex<String> = Mutex::new(String::new());
static WHEEL_STEPS: AtomicI32 = AtomicI32::new(0);
static HOOKED_HWND: AtomicIsize = AtomicIsize::new(0);
static OLD_WNDPROC: AtomicIsize = AtomicIsize::new(0);
static WINDOW_HOOK_FAILED: Mutex<bool> = Mutex::new(false);

/// Whether the input hooks are installed and the per-frame step is live.
pub fn ready() -> bool {
    STATE.lock().map(|g| g.is_some()).unwrap_or(false)
}

/// Stores the new settings. When input is already running the active profile
/// is compiled again at once, so a rebind applies in the next game frame.
pub fn sync_settings(settings: &Settings) {
    if let Ok(mut pending) = PENDING.lock() {
        *pending = Some(settings.clone());
    }
    if let Ok(mut guard) = STATE.lock() {
        if let Some(state) = guard.as_mut() {
            recompile(state, settings);
        }
    }
}

fn recompile(state: &mut InputState, settings: &Settings) {
    let (compiled, notes) = compile_bindings(settings, &state.hashes);
    let targets: usize = compiled.iter().map(|b| b.targets.len()).sum();
    for note in notes {
        log::line(&note);
    }
    log::line(&format!(
        "input: profile '{}' -> {} key(s), {} game action target(s)",
        settings.active_profile,
        compiled.len(),
        targets
    ));
    state.bindings = compiled;
    state.map_pan_keys = map_pan_keys(settings);
    state.menu_hover = settings.mouse.menu_hover;
    state.pointer_sensitivity = settings.mouse.sensitivity;
    state.last.clear();
    state.hist.clear();
    camera::set_mouse(&settings.mouse);
}

/// The keys of the active profile's movement actions (move forward, backward,
/// left, right): they pan the map, as truekeys' on-foot walk keys do.
fn map_pan_keys(settings: &Settings) -> [Option<u16>; 4] {
    let profile = settings.profiles.get(&settings.active_profile);
    ["move_forward", "move_backward", "move_left", "move_right"].map(|id| {
        profile.and_then(|p| p.get(id)).and_then(|keys| {
            keys.iter().find_map(|k| {
                let code = keymap::key_code(k)?;
                (code < 0x100 && !keymap::is_mouse_button(code)).then_some(code)
            })
        })
    })
}

/// The Windows cursor in the game window's client area: (x, y as a share of
/// the client area, client width, client height). None when outside the
/// window's process reach or the window has no client area.
fn cursor_in_client(hwnd: Hwnd) -> Option<(f32, f32, f32, f32)> {
    unsafe {
        let mut rect = win::Rect { left: 0, top: 0, right: 0, bottom: 0 };
        if win::GetClientRect(hwnd, &mut rect) == 0 {
            return None;
        }
        let mut origin = win::Point { x: 0, y: 0 };
        if win::ClientToScreen(hwnd, &mut origin) == 0 {
            return None;
        }
        let mut pos = win::Point { x: 0, y: 0 };
        if win::GetCursorPos(&mut pos) == 0 {
            return None;
        }
        let (w, h) = (rect.right - rect.left, rect.bottom - rect.top);
        if w <= 0 || h <= 0 {
            return None;
        }
        let nx = ((pos.x - origin.x) as f32 / w as f32).clamp(0.0, 1.0);
        let ny = ((pos.y - origin.y) as f32 / h as f32).clamp(0.0, 1.0);
        Some((nx, ny, w as f32, h as f32))
    }
}

/// Tries to find the game image and install the hooks. Safe to call in a
/// loop: logs a start failure only when the reason changes.
pub fn try_start() {
    if ready() {
        return;
    }
    match start() {
        Ok(()) => {}
        Err(err) => {
            if let Ok(mut last) = LAST_START_LOG.lock() {
                if *last != err {
                    log::line(&format!("input: {err}"));
                    *last = err;
                }
            }
        }
    }
}

fn start() -> Result<(), String> {
    let base = game::find_and_store();
    if base == 0 {
        return Err("game image not found in this process; waiting".to_string());
    }
    let size = game::image_size(base);
    if size == 0 || !game::readable(base + ACTION_HASH_TABLE, hooks::ACTIONS * 4) {
        return Err("game image is not readable yet (moved or unmapped); waiting".to_string());
    }
    let mut hashes = Vec::with_capacity(hooks::ACTIONS);
    unsafe {
        for i in 0..hooks::ACTIONS {
            hashes.push(((base + ACTION_HASH_TABLE) as *const u32).add(i).read_unaligned());
        }
    }
    if hashes.get(0x33).copied() != Some(game::joaat("INPUT_ATTACK")) {
        return Err("action table does not match the supported build; controls off".to_string());
    }
    let mut notes = Vec::new();
    let installed = hooks::install(base, size, &mut notes, tick);
    log::line(&format!(
        "hooks: action values {}, pressed bit {}, input update {}, hidden mapping walk {}, map camera {}, mouse look {}, menu hover {}, right stick {}, keycap prompts {} (base {base:#x})",
        if installed.rows { "on" } else { "OFF" },
        if installed.digital { "on" } else { "OFF" },
        if installed.input { "on" } else { "OFF" },
        if installed.lookup { "on" } else { "OFF" },
        if installed.map { "on" } else { "OFF" },
        if installed.look { "on" } else { "OFF" },
        if installed.menu { "on" } else { "OFF" },
        if installed.stick { "on" } else { "OFF" },
        if installed.glyphs { "on" } else { "OFF" },
    ));
    if !installed.stick {
        log::line("hooks: right stick hook failed; the weapon wheel pointer is off");
    }
    for note in notes {
        log::line(&format!("hooks: {note}"));
    }
    if !installed.input {
        return Err("input update hook failed; per-frame step is not running".to_string());
    }
    let settings = PENDING
        .lock()
        .ok()
        .and_then(|g| g.clone())
        .unwrap_or_default();
    let mut native_want: BTreeMap<usize, (u16, u16, u8)> = BTreeMap::new();
    let mut native_missing = Vec::new();
    let tables: [(&[(&str, u16, u16)], u8); 3] = [
        (NATIVE_FOOT_KEYS, CTX_FOOT),
        (NATIVE_MENU_KEYS, CTX_MENU),
        (NATIVE_WHEEL_KEYS, CTX_WHEEL),
    ];
    for &(table, ctx) in &tables {
        for &(name, key, second) in table {
            match resolve_name(&hashes, name) {
                Some(id) => {
                    // Pause and feed messages work in gameplay too (truekeys
                    // has them on Esc in every state). The aim layer keeps
                    // truekeys' X: switch shoulder while aiming, holster
                    // otherwise.
                    let ctx = match name {
                        "FRONTEND_PAUSE" | "FEED_MESSAGE_START" => CTX_ANY,
                        "SWITCH_SHOULDER" => ctx | CTX_AIM,
                        "TOGGLE_HOLSTER" => ctx | CTX_NO_AIM,
                        _ => ctx,
                    };
                    native_want.insert(id, (key, if second == 0 { key } else { second }, ctx));
                }
                None => native_missing.push(name),
            }
        }
    }
    log::line(&format!(
        "input: native keys for {} action(s)",
        native_want.len()
    ));
    if !native_missing.is_empty() {
        log::line(&format!(
            "input: native key action(s) not in this build's table: {}",
            native_missing.join(", ")
        ));
    }
    let pad_y_actions: Vec<usize> = PAD_Y_ACTIONS
        .iter()
        .filter_map(|name| resolve_name(&hashes, name))
        .collect();
    let lockon_extra: Vec<usize> = ["TALK", "INTERACT_LOCKON_Y"]
        .iter()
        .filter_map(|name| resolve_name(&hashes, name))
        .collect();
    let map_click_targets: Vec<usize> = {
        let mut ids: Vec<usize> = game_actions::targets("menu_accept", "Enter")
            .iter()
            .filter_map(|(name, _)| resolve_name(&hashes, name))
            .collect();
        ids.dedup();
        ids
    };
    let mind = |name: &str| resolve_name(&hashes, name);
    let wheel_x_ids = [
        mind("HUD_QUICK_SELECT_RIGHT_AXIS_X"),
        mind("RADIAL_MENU_NAV_LR"),
    ];
    let wheel_y_ids = [
        mind("HUD_QUICK_SELECT_RIGHT_AXIS_Y"),
        mind("RADIAL_MENU_NAV_UD"),
    ];
    let mg_ids = [
        mind("LOCKPICK_LEFT_LR"),
        mind("LOCKPICK_LEFT_UD"),
        mind("LOCKPICK_RIGHT_LR"),
        mind("LOCKPICK_RIGHT_UD"),
        mind("LOCKPICK_SINGLE_STICK_LR"),
        mind("LOCKPICK_SINGLE_STICK_UD"),
        mind("SNAPGUN_LR"),
        mind("SNAPGUN_UD"),
    ];
    let mut state = InputState {
        hashes,
        bindings: Vec::new(),
        native_want,
        pad_y_actions,
        lockon_extra,
        native: native::Native::default(),
        last: BTreeMap::new(),
        hist: BTreeMap::new(),
        wheel_queue: 0,
        wheel_until: [0; 2],
        wheel_next: 0,
        in_menu: false,
        phone_on: false,
        on_map: false,
        map_pan_keys: [None; 4],
        map_pan_run: None,
        map_step_ms: 0,
        map_button: false,
        map_moved: 0,
        map_dragging: false,
        map_cursor_last: None,
        map_click_until: 0,
        map_click_targets,
        menu_hover: settings.mouse.menu_hover,
        menu_hover_on: false,
        lr_queue: 0,
        lr_next: 0,
        lr_tap: None,
        menu_pointer: (0.5, 0.5),
        wheel_x_ids,
        wheel_y_ids,
        mg_ids,
        pointer_sensitivity: settings.mouse.sensitivity,
        wheel_ptr: (0.0, 0.0),
        wheel_was_open: false,
        mg_ptr: (0.0, 0.0),
        mg_was: false,
    };
    recompile(&mut state, &settings);
    if let Ok(mut guard) = STATE.lock() {
        *guard = Some(state);
    }
    log::line(&format!(
        "input: controls started ({} keys in the action table)",
        hooks::ACTIONS
    ));
    Ok(())
}

/// Resolves a game action name (`INPUT_` is added) to its index in the game's
/// action table.
fn resolve_name(hashes: &[u32], name: &str) -> Option<usize> {
    // `ID_<hex>` is an action by index (unnamed actions in the dump).
    if let Some(hex) = name.strip_prefix("ID_") {
        let index = usize::from_str_radix(hex, 16).ok()?;
        return (index < hashes.len() && hashes[index] != 0).then_some(index);
    }
    let hash = game::joaat(&format!("INPUT_{name}"));
    hashes.iter().position(|&h| h == hash)
}

fn compile_bindings(
    settings: &Settings,
    hashes: &[u32],
) -> (Vec<CompiledBinding>, Vec<String>) {
    let (raw, mut notes) = bindings::compile(settings);
    let mut cache: HashMap<&'static str, Option<usize>> = HashMap::new();
    let mut out = Vec::new();
    let mut unknown_game: Vec<&str> = Vec::new();
    for binding in raw {
        let mut targets = Vec::new();
        for (name, value) in binding.targets {
            let id = *cache
                .entry(name)
                .or_insert_with(|| resolve_name(hashes, name));
            match id {
                Some(id) => targets.push((id, value)),
                None => {
                    if !unknown_game.contains(&name) {
                        unknown_game.push(name);
                    }
                }
            }
        }
        if !targets.is_empty() {
            out.push(CompiledBinding {
                code: binding.code,
                action_id: binding.action_id,
                targets,
            });
        }
    }
    if !unknown_game.is_empty() {
        notes.push(format!(
            "input: game action(s) not in this build's table: {}",
            unknown_game.join(", ")
        ));
    }
    (out, notes)
}

// --- Keyboard and mouse --------------------------------------------------------------------

/// Copies the game's current keyboard buffer (truekeys host keys.rs).
fn read_game_keyboard(base: usize) -> [u8; 256] {
    let mut table = [0u8; 256];
    unsafe {
        let index = || ((base + KEYBOARD_CURRENT) as *const u32).read_volatile() & 1;
        let mut cur = index();
        for _ in 0..4 {
            let from = (base + KEYBOARD_STATE + 256 * cur as usize) as *const u8;
            for i in 0..256 {
                table[i] = from.add(i).read_volatile();
            }
            let after = index();
            if after == cur {
                break;
            }
            cur = after;
        }
    }
    table
}

/// The navigation key a numpad key doubles as with NumLock off.
fn numpad_twin(numpad: u16) -> Option<u16> {
    Some(match numpad {
        0x60 => 0x2D,
        0x61 => 0x23,
        0x62 => 0x28,
        0x63 => 0x22,
        0x64 => 0x25,
        0x66 => 0x27,
        0x67 => 0x24,
        0x68 => 0x26,
        0x69 => 0x21,
        0x6E => 0x2E,
        _ => return None,
    })
}

/// The foreground window, if it belongs to this process.
fn focused_window() -> Option<Hwnd> {
    unsafe {
        let hwnd = win::GetForegroundWindow();
        if hwnd.is_null() {
            return None;
        }
        let mut owner = 0u32;
        win::GetWindowThreadProcessId(hwnd, &mut owner);
        (owner == win::GetCurrentProcessId()).then_some(hwnd)
    }
}

fn key_down(
    code: u16,
    table: &[u8; 256],
    focused: bool,
    now: u64,
    wheel_until: [u64; 2],
) -> bool {
    match code {
        keymap::WHEEL_UP => now < wheel_until[0],
        keymap::WHEEL_DOWN => now < wheel_until[1],
        c if keymap::is_mouse_button(c) => focused && win::async_key_down(c),
        // Extended keys: also as the OS has them (some hosts store their scan
        // codes without the 0xE0, so the game's table has them as numpad keys).
        c @ (0x21..=0x28 | 0x2D | 0x2E) => {
            table[c as usize] & KEY_DOWN != 0 || (focused && win::async_key_down(c))
        }
        c @ (0x60..=0x69 | 0x6E)
            if focused
                && numpad_twin(c).is_some_and(|t| win::async_key_down(t)) =>
        {
            table[c as usize] & KEY_DOWN != 0 && win::async_key_down(c)
        }
        c if (c as usize) < 256 => table[c as usize] & KEY_DOWN != 0,
        _ => false,
    }
}

// --- Mouse wheel window procedure ----------------------------------------------------------

unsafe extern "system" fn wheel_wndproc(hwnd: Hwnd, msg: u32, wparam: usize, lparam: isize) -> isize {
    if camera::wndproc_before(hwnd, msg, wparam, lparam) {
        return 0;
    }
    if msg == win::WM_MOUSEWHEEL {
        let delta = ((wparam >> 16) as u16 as i16) as i32;
        if delta != 0 {
            WHEEL_STEPS.fetch_add(delta.signum(), Ordering::Relaxed);
        }
    }
    win::CallWindowProcW(OLD_WNDPROC.load(Ordering::Acquire), hwnd, msg, wparam, lparam)
}

/// Subclasses the game window once so the mouse wheel reaches falsekeys.
fn hook_wheel(hwnd: Hwnd) {
    if HOOKED_HWND.load(Ordering::Relaxed) != 0 {
        return;
    }
    unsafe {
        let old = win::GetWindowLongPtrW(hwnd, win::GWLP_WNDPROC);
        if old == 0 {
            return;
        }
        let prev = win::SetWindowLongPtrW(hwnd, win::GWLP_WNDPROC, wheel_wndproc as *const () as isize);
        if prev == 0 {
            if let Ok(mut failed) = WINDOW_HOOK_FAILED.lock() {
                if !*failed {
                    *failed = true;
                    log::line("input: could not listen for the mouse wheel on the game window");
                }
            }
            return;
        }
        OLD_WNDPROC.store(prev, Ordering::Release);
        HOOKED_HWND.store(hwnd as isize, Ordering::Release);
        log::line("input: mouse wheel listener installed on the game window");
    }
}

// --- Per-frame step ------------------------------------------------------------------------

/// Runs right after the game's input update, once per game frame.
fn tick() {
    let base = game::base();
    if base == 0 {
        return;
    }
    let Ok(mut guard) = STATE.try_lock() else {
        return;
    };
    let Some(state) = guard.as_mut() else {
        return;
    };
    let now = win::now_ms();
    let focus = focused_window();
    if let Some(hwnd) = focus {
        hook_wheel(hwnd);
    }

    // The state the game is in decides which native keys are pushed: a key of
    // another state would leak into gameplay (Shift's stats key pressed C and
    // looked behind, Enter jumped, Backspace crouched).
    let menu = in_menu(base);
    if menu != state.in_menu {
        state.in_menu = menu;
        log::line(if menu { "input: state menu" } else { "input: state gameplay" });
    }
    let phone = if menu { false } else { phone_open(base) };
    if phone != state.phone_on {
        state.phone_on = phone;
        log::line(if phone { "input: phone open" } else { "input: phone closed" });
    }
    // Mouse look and the cursor lock: raw mouse input starts once the game
    // window has focus; in gameplay the cursor is pinned to the centre and
    // hidden, in menus and on the map it is free inside the window.
    if focus.is_some() {
        camera::start_raw_input();
    }
    camera::sync_cursor(focus, !menu, now);

    let table = read_game_keyboard(base);
    let focused = focus.is_some();

    // Lockpick minigames (slim jim, hotwire, snap gun) read their stick
    // actions while one is open (truekeys' minigame detection).
    for (slot, id) in hooks::MINIGAME_STATES.iter().zip(state.mg_ids) {
        // SAFETY: the game image is mapped; action_state handles missing rows.
        let st = id
            .and_then(|id| unsafe { hooks::action_state(base, id) })
            .unwrap_or(0);
        slot.store(st, Ordering::Relaxed);
    }
    let mg_seen = hooks::minigame_frame();
    let lockpick = mg_seen != 0 && hooks::frame().wrapping_sub(mg_seen) <= 6;

    // The world map: while its camera was drawn within the last 300 ms the
    // mouse moves its cursor, a left drag and the movement keys pan it and the
    // wheel zooms it (truekeys' [map] section clears WheelUp/WheelDown and
    // zooms through the map's own camera instead).
    let on_map = menu && map::open(now, 300);
    if on_map != state.on_map {
        state.on_map = on_map;
        map::clear();
        state.map_pan_run = None;
        state.map_button = false;
        state.map_moved = 0;
        state.map_dragging = false;
        state.map_cursor_last = None;
        state.map_step_ms = now;
        if on_map {
            state.wheel_queue = 0;
            state.wheel_until = [0; 2];
        } else {
            state.map_click_until = 0;
        }
        log::line(if on_map { "input: map open" } else { "input: map closed" });
    }

    // Menu hover (truekeys menu.rs): while a menu (not the map) is up and the
    // option is on, the Windows pointer picks the focused item. A left click
    // over an item becomes the menu's native accept key; on the Settings
    // screen the `<` / `>` arrows and slider bars become Left / Right presses.
    let left_down = focused && win::async_key_down(0x01);
    let menu_here = state.menu_hover && menu && !on_map && focused && crate::menu::installed();
    if menu_here {
        // Keep the last pointer when the cursor cannot be read this frame.
        if let Some((nx, ny, _, _)) = focus.and_then(cursor_in_client) {
            state.menu_pointer = (nx, ny);
        }
        let (nx, ny) = state.menu_pointer;
        crate::menu::set_pointer(true, nx, ny);
        if !state.menu_hover_on {
            state.menu_hover_on = true;
            log::line("menu: hover on (the item under the pointer gets the focus)");
        }
    } else if state.menu_hover_on {
        state.menu_hover_on = false;
        state.menu_pointer = (0.5, 0.5);
        crate::menu::set_pointer(false, 0.5, 0.5);
        log::line("menu: hover off");
    }
    let menu_active = menu_here && state.menu_hover_on;
    crate::menu::set_button(menu_active && left_down);
    let on_control = menu_active && crate::menu::on_control();
    let click_blocked = menu_active && !crate::menu::click_allowed();
    if menu_active {
        state.lr_queue = (state.lr_queue + crate::menu::take_lr()).clamp(-10, 10);
    } else {
        state.lr_queue = 0;
    }
    if state.lr_queue != 0 && now >= state.lr_next {
        // The game's Settings rows change with the menu's stick right / left
        // actions (D / A), not with the Right / Left arrow key actions.
        let code = if state.lr_queue > 0 { 0x44 } else { 0x41 };
        state.lr_tap = Some((code, now + LR_HOLD_MS));
        state.lr_next = now + LR_HOLD_MS + LR_GAP_MS;
        state.lr_queue -= state.lr_queue.signum();
    }
    if state.lr_tap.is_some_and(|(_, until)| now >= until) {
        state.lr_tap = None;
    }
    let menu_click = menu_active && left_down && !on_control && !click_blocked;

    // Scroll notches become key presses one at a time: each press lasts
    // WHEEL_MS, then the key is up for a gap before the next; at most two
    // notches wait. On the map they go to the map zoom instead.
    let wheel = WHEEL_STEPS.swap(0, Ordering::Relaxed);
    if on_map {
        if wheel != 0 {
            map::zoom(wheel as f32);
        }
    } else {
        if wheel != 0 {
            if state.wheel_queue.signum() != wheel.signum() {
                state.wheel_queue = 0;
            }
            state.wheel_queue = (state.wheel_queue + wheel).clamp(-2, 2);
        }
        if state.wheel_queue != 0 && now >= state.wheel_next {
            let i = if state.wheel_queue > 0 { 0 } else { 1 };
            state.wheel_until[i] = now + WHEEL_MS;
            state.wheel_next = now + WHEEL_MS + WHEEL_GAP_MS;
            state.wheel_queue -= state.wheel_queue.signum();
            // In a menu the notch moves the selection: the hover leaves it there until the mouse moves.
            if state.menu_hover_on {
                crate::menu::wheel_moved();
            }
        }
    }

    if on_map {
        let dt = now.saturating_sub(state.map_step_ms).min(100);
        state.map_step_ms = now;
        // The movement keys pan the map and do not reach the menu aliases.
        let [up, down, left, right] = state
            .map_pan_keys
            .map(|k| k.is_some_and(|code| key_down(code, &table, focused, now, [0; 2])));
        let (x, y) = (i32::from(right) - i32::from(left), i32::from(down) - i32::from(up));
        if (x, y) == (0, 0) || !focused {
            state.map_pan_run = None;
        } else {
            let start = state
                .map_pan_run
                .filter(|&(ox, oy, _)| (ox, oy) == (x, y))
                .map_or(now, |(_, _, start)| start);
            state.map_pan_run = Some((x, y, start));
            if dt != 0 {
                let (dx, dy) =
                    map::keyboard_pan_step(x, y, now.saturating_sub(start), dt, MAP_PAN_SPEED);
                map::pan(dx, dy);
            }
        }
        // Left button: a drag pans the map; a click without a drag is a menu
        // accept tap on release. The mouse cursor is the Windows cursor in the
        // game window's client area.
        let button = focused && win::async_key_down(0x01);
        if button && !state.map_button {
            state.map_moved = 0;
            state.map_dragging = false;
        }
        if !button && state.map_button && !state.map_dragging {
            state.map_click_until = now + MAP_CLICK_MS;
        }
        if !button {
            state.map_dragging = false;
        }
        state.map_button = button;
        if let Some(hwnd) = focus {
            if let Some((nx, ny, w, h)) = cursor_in_client(hwnd) {
                if let Some((px, py, pw, ph)) = state.map_cursor_last {
                    let (dx, dy) = (nx - px, ny - py);
                    if button && (dx != 0.0 || dy != 0.0) {
                        state.map_moved +=
                            ((dx.abs() * pw) + (dy.abs() * ph)).round() as i32;
                        if state.map_moved > MAP_CLICK_SLOP && !state.map_dragging {
                            state.map_dragging = true;
                            log::line("input: map drag");
                        }
                    }
                }
                if state
                    .map_cursor_last
                    .map(|(px, py, _, _)| px != nx || py != ny)
                    .unwrap_or(true)
                {
                    map::cursor_to(nx, ny, state.map_dragging);
                }
                state.map_cursor_last = Some((nx, ny, w, h));
            }
        }
    }

    let mut values: BTreeMap<usize, f32> = BTreeMap::new();
    let mut wheel_open = false;
    let mut aiming = false;
    for binding in &state.bindings {
        // The left button belongs to the map, to a Settings control, or to an
        // item under the pointer; it must not leak into gameplay actions then.
        let mouse_off = (on_map || (menu_active && (on_control || click_blocked)))
            && binding.code == 0x01;
        if mouse_off
            || (on_map
                && state
                    .map_pan_keys
                    .iter()
                    .flatten()
                    .any(|&k| k == binding.code))
        {
            continue;
        }
        if key_down(binding.code, &table, focused, now, state.wheel_until) {
            if binding.action_id == "weapon_wheel" {
                wheel_open = true;
            }
            if binding.action_id == "aim" {
                aiming = true;
            }
            for &(id, value) in &binding.targets {
                *values.entry(id).or_insert(0.0) += value;
            }
        }
    }
    // The mouse pointer in the weapon wheel (truekeys mouse()): the counts
    // move a point inside the stick circle; past 0.3 it drives the wheel's
    // right-stick actions and the pad's right stick.
    let mut next_rstick: Option<(f32, f32)> = None;
    if wheel_open {
        if !state.wheel_was_open {
            state.wheel_ptr = (0.0, 0.0);
            log::line("input: weapon wheel open (mouse moves the pointer)");
        }
        state.wheel_was_open = true;
        let (dx, dy) = camera::take_counts();
        let s = 0.004 * state.pointer_sensitivity;
        let (mut x, mut y) = (
            state.wheel_ptr.0 + dx as f32 * s,
            state.wheel_ptr.1 + dy as f32 * s,
        );
        let len = (x * x + y * y).sqrt();
        if len > 1.0 {
            x /= len;
            y /= len;
        }
        state.wheel_ptr = (x, y);
        if len > 0.3 {
            for (ids, v) in [(state.wheel_x_ids, x), (state.wheel_y_ids, y)] {
                for id in ids.into_iter().flatten() {
                    *values.entry(id).or_insert(0.0) += v;
                }
            }
            next_rstick = Some((x, y));
        }
    } else if state.wheel_was_open {
        state.wheel_was_open = false;
        log::line("input: weapon wheel closed");
    }
    // Lockpick minigames (truekeys): the mouse is the right stick there, and
    // WASD keeps driving the left stick.
    if lockpick != state.mg_was {
        state.mg_was = lockpick;
        state.mg_ptr = (0.0, 0.0);
        log::line(if lockpick {
            "input: minigame open (mouse moves the right stick)"
        } else {
            "input: minigame closed"
        });
    }
    if lockpick {
        let (dx, dy) = camera::take_counts();
        let s = 0.004 * state.pointer_sensitivity;
        let (mut x, mut y) = (
            state.mg_ptr.0 + dx as f32 * s,
            state.mg_ptr.1 + dy as f32 * s,
        );
        let len = (x * x + y * y).sqrt();
        if len > 1.0 {
            x /= len;
            y /= len;
        }
        state.mg_ptr = (x, y);
        // Stick axes: right is +, down is + (as the mouse).
        for (id, v) in state.mg_ids[2..].iter().zip([x, y, x, y, x, y]) {
            let Some(id) = *id else { continue };
            if v != 0.0 {
                *values.entry(id).or_insert(0.0) += v;
            }
        }
    }
    hooks::set_right_stick(next_rstick);
    if on_map && now < state.map_click_until {
        for &id in &state.map_click_targets {
            *values.entry(id).or_insert(0.0) += 1.0;
        }
    }
    // Mouse look: the mouse turns the camera in gameplay (not in menus or on
    // the map, not while the weapon wheel is held and not in a minigame).
    let look_active = focused && !menu && !wheel_open && !lockpick;
    camera::set_native(look_active, aiming);

    // Native key path: hold the key of each on-foot native action while the
    // action is active, queueing the key edges for the game's own input queue.
    // The game then drives these actions itself, row and listeners; the mod's
    // row copy must not answer for them, or the game skips their update.
    let mut held_native: Vec<u16> = Vec::new();
    let mut pad_y = false;
    for (&id, &(key, second, ctx)) in &state.native_want {
        if aiming && state.lockon_extra.contains(&id) {
            values.remove(&id);
            continue;
        }
        if values.get(&id).copied().unwrap_or(0.0).abs() > 0.0
            && native_allowed(ctx, state.in_menu, state.phone_on, wheel_open, aiming)
        {
            for k in [key, second] {
                if !held_native.contains(&k) {
                    held_native.push(k);
                }
            }
            if state.pad_y_actions.contains(&id) && !aiming {
                pad_y = true;
            }
        }
        values.remove(&id);
    }
    // A click over a menu item presses the native accept key (Space, as
    // truekeys' `Mouse1 = key:Space` in menus); a Settings step presses the
    // menu's native right / left key (D / A).
    if menu_click && !held_native.contains(&0x20) {
        held_native.push(0x20);
    }
    if let Some((code, _)) = state.lr_tap {
        if !held_native.contains(&code) {
            held_native.push(code);
        }
    }
    state.native.catch_hidden(base);
    state.native.apply(base, &state.native_want);
    native::push_keys(base, &mut state.native, held_native, pad_y);

    // Publish every action with a value now or last tick (so "just released"
    // reads right), with the history ring.
    let mut next_last: BTreeMap<usize, f32> = BTreeMap::new();
    for (&id, &v) in values.iter() {
        let v = v.clamp(-1.0, 1.0);
        if v != 0.0 {
            next_last.insert(id, v);
        }
    }
    let clock = unsafe { ((base + hooks::INPUT_CLOCK) as *const u32).read_unaligned() };
    let ids: BTreeSet<usize> = next_last
        .keys()
        .chain(state.last.keys())
        .chain(state.hist.keys())
        .copied()
        .collect();
    for &id in &ids {
        let v = next_last.get(&id).copied().unwrap_or(0.0);
        let h = state.hist.entry(id).or_default();
        if h.last().map(|e| e.0) != Some(v) && !(h.is_empty() && v == 0.0) {
            h.push((v, clock));
            if h.len() > hooks::RING {
                h.remove(0);
            }
        }
    }
    state
        .hist
        .retain(|_, h| h.last().is_some_and(|&(v, t)| v != 0.0 || clock.wrapping_sub(t) < 3000));

    let mut drive = Vec::new();
    for &id in &ids {
        // SAFETY: the game image is mapped; action_state handles missing rows.
        let Some(st) = (unsafe { hooks::action_state(base, id) }) else {
            continue;
        };
        drive.push(hooks::Drive {
            state: st,
            id,
            cur: next_last.get(&id).copied().unwrap_or(0.0),
            prev: state.last.get(&id).copied().unwrap_or(0.0),
            history: state.hist.get(&id).cloned().unwrap_or_default(),
        });
    }
    hooks::publish(&drive);
    state.last = next_last;
}

/// Number of bindings that have at least one game action (for tests/logs).
#[allow(dead_code)]
pub fn mapped_action_count(settings: &Settings, hashes: &[u32]) -> usize {
    let mut total = 0;
    for action in KEY_ACTIONS {
        if let Some(keys) = settings
            .profiles
            .get(&settings.active_profile)
            .and_then(|p| p.get(action.id))
        {
            if keys.iter().any(|k| {
                game_actions::targets(action.id, k)
                    .iter()
                    .any(|(name, _)| resolve_name(hashes, name).is_some())
            }) {
                total += 1;
            }
        }
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_name_reads_index_actions_and_hashes_names() {
        let mut hashes = vec![0u32; hooks::ACTIONS];
        hashes[0x34b] = 0xb81a_7688;
        hashes[0x33] = game::joaat("INPUT_ATTACK");
        assert_eq!(resolve_name(&hashes, "ID_34B"), Some(0x34b));
        assert_eq!(resolve_name(&hashes, "ATTACK"), Some(0x33));
        assert_eq!(resolve_name(&hashes, "ID_FFF"), None);
        assert_eq!(resolve_name(&hashes, "MISSING"), None);
    }

    #[test]
    fn native_keys_belong_to_one_context() {
        let tables: [(&[(&str, u16, u16)], u8); 3] = [
            (NATIVE_FOOT_KEYS, CTX_FOOT),
            (NATIVE_MENU_KEYS, CTX_MENU),
            (NATIVE_WHEEL_KEYS, CTX_WHEEL),
        ];
        let mut seen = BTreeSet::new();
        for (table, _) in tables {
            for &(name, _, _) in table {
                assert!(seen.insert(name), "{name} is in two native tables");
            }
        }
        assert!(NATIVE_FOOT_KEYS.iter().any(|&(name, _, _)| name == "LOOK_BEHIND"));
        assert!(!NATIVE_FOOT_KEYS
            .iter()
            .any(|&(name, _, _)| name == "HUD_QUICK_SELECT_AUDIO_PLAY_PAUSE"));
        assert!(NATIVE_WHEEL_KEYS
            .iter()
            .any(|&(name, _, _)| name == "HUD_QUICK_SELECT_AUDIO_PLAY_PAUSE"));
    }

    #[test]
    fn native_keys_follow_the_game_state() {
        // On foot and in vehicles only the gameplay keys apply.
        assert!(native_allowed(CTX_FOOT, false, false, false, false));
        assert!(!native_allowed(CTX_MENU, false, false, false, false));
        assert!(!native_allowed(CTX_WHEEL, false, false, false, false));
        // In menus only the menu keys apply; pause works in every state.
        assert!(native_allowed(CTX_MENU, true, false, false, false));
        assert!(native_allowed(CTX_ANY, true, false, false, false));
        assert!(!native_allowed(CTX_FOOT, true, false, false, false));
        assert!(!native_allowed(CTX_WHEEL, true, false, false, false));
        // While the wheel is held open, its keys and the gameplay keys apply.
        assert!(native_allowed(CTX_WHEEL, false, false, true, false));
        assert!(native_allowed(CTX_FOOT, false, false, true, false));
        assert!(!native_allowed(CTX_MENU, false, false, true, false));
        // An open phone lets the menu keys through beside gameplay.
        assert!(native_allowed(CTX_MENU, false, true, false, false));
        assert!(native_allowed(CTX_FOOT, false, true, false, false));
        assert!(!native_allowed(CTX_WHEEL, false, true, false, false));
        // The aim layer: switch shoulder only while aiming, no holster then.
        assert!(!native_allowed(CTX_FOOT | CTX_AIM, false, false, false, false));
        assert!(native_allowed(CTX_FOOT | CTX_AIM, false, false, false, true));
        assert!(native_allowed(CTX_FOOT | CTX_NO_AIM, false, false, false, false));
        assert!(!native_allowed(CTX_FOOT | CTX_NO_AIM, false, false, false, true));
    }
}
