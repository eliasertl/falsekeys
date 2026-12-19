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

use crate::game;
use crate::hooks;
use crate::log;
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
/// The interaction actions of the `interact` binding: their listeners (the
/// interaction prompts and the door and pickup logic) run from the game's
/// per-action input entry, not from the action value rows.
const NATIVE_ACTION_NAMES: [&str; 7] = [
    "CONTEXT",
    "CONTEXT_Y",
    "LOOT",
    "TALK",
    "INTERACT_LOCKON_Y",
    "DYNAMIC_SCENARIO",
    "PICKUP",
];

struct CompiledBinding {
    code: u16,
    targets: Vec<(usize, f32)>,
}

struct InputState {
    hashes: Vec<u32>,
    bindings: Vec<CompiledBinding>,
    /// Game action id -> key code for the game's native key bindings.
    native_want: BTreeMap<usize, u16>,
    /// The distinct key codes in `native_want`.
    native_codes: Vec<u16>,
    /// Game action ids whose values go through the game's per-action input
    /// entry while held (the actions whose listeners the game fires itself).
    native_actions: Vec<usize>,
    /// Native-action ids already logged as sent, or as not sent.
    native_sent: BTreeSet<usize>,
    native: native::Native,
    last: BTreeMap<usize, f32>,
    hist: BTreeMap<usize, Vec<(f32, u32)>>,
    wheel_queue: i32,
    wheel_until: [u64; 2],
    wheel_next: u64,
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
    let (want, codes, native_notes) = compile_native(settings, &state.hashes);
    let targets: usize = compiled.iter().map(|b| b.targets.len()).sum();
    for note in notes.into_iter().chain(native_notes) {
        log::line(&note);
    }
    log::line(&format!(
        "input: profile '{}' -> {} key(s), {} game action target(s)",
        settings.active_profile,
        compiled.len(),
        targets
    ));
    log::line(&format!(
        "input: native keys for {} game action(s) ({} key code(s))",
        want.len(),
        codes.len()
    ));
    state.bindings = compiled;
    state.native_want = want;
    state.native_codes = codes;
    state.native_actions = NATIVE_ACTION_NAMES
        .iter()
        .filter_map(|n| resolve_name(&state.hashes, n))
        .collect();
    state.native_sent.clear();
    state.last.clear();
    state.hist.clear();
}

/// Compiles the native key bindings from the active profile: the first key of
/// each action becomes the key in that action's game action source lists.
/// Wheel notches cannot be a device key and stay on the action value path.
fn compile_native(
    settings: &Settings,
    hashes: &[u32],
) -> (BTreeMap<usize, u16>, Vec<u16>, Vec<String>) {
    let mut want: BTreeMap<usize, u16> = BTreeMap::new();
    let mut notes = Vec::new();
    let Some(profile) = settings.profiles.get(&settings.active_profile) else {
        return (want, Vec::new(), notes);
    };
    let mut skipped_dupes = 0usize;
    for action in KEY_ACTIONS {
        if action.id == falsekeys_controls::actions::OPEN_KEYBINDS_ID {
            continue;
        }
        let Some(keys) = profile.get(action.id) else {
            continue;
        };
        let Some(key_name) = keys.first() else {
            continue;
        };
        let Some(code) = keymap::key_code(key_name).filter(|&c| c <= 0xFF) else {
            continue;
        };
        for (name, _) in game_actions::targets(action.id, key_name) {
            let Some(id) = resolve_name(hashes, name) else {
                continue;
            };
            match want.get(&id) {
                Some(&bound) if bound == code => {}
                Some(_) => skipped_dupes += 1,
                None => {
                    want.insert(id, code);
                }
            }
        }
    }
    if skipped_dupes > 0 {
        notes.push(format!(
            "native: {skipped_dupes} game action target(s) already bound to another key; kept the first"
        ));
    }
    let mut codes: Vec<u16> = want.values().copied().collect();
    codes.sort_unstable();
    codes.dedup();
    (want, codes, notes)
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
    if size == 0 {
        return Err("game image size is 0".to_string());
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
        "hooks: action values {}, pressed bit {}, pad {}, input update {} (base {base:#x})",
        if installed.rows { "on" } else { "OFF" },
        if installed.digital { "on" } else { "OFF" },
        if installed.pad { "drop on" } else { "OFF" },
        if installed.input { "on" } else { "OFF" },
    ));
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
    let mut state = InputState {
        hashes,
        bindings: Vec::new(),
        native_want: BTreeMap::new(),
        native_codes: Vec::new(),
        native_actions: Vec::new(),
        native_sent: BTreeSet::new(),
        native: native::Native::default(),
        last: BTreeMap::new(),
        hist: BTreeMap::new(),
        wheel_queue: 0,
        wheel_until: [0; 2],
        wheel_next: 0,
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

    // Scroll notches become key presses one at a time: each press lasts
    // WHEEL_MS, then the key is up for a gap before the next; at most two
    // notches wait.
    let wheel = WHEEL_STEPS.swap(0, Ordering::Relaxed);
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
    }

    // Native key path: attach the game's keyboard device and give each bound
    // action its own key source list (retried every frame).
    state.native.apply(base, &state.native_want.clone());

    let table = read_game_keyboard(base);
    let focused = focus.is_some();
    let mut values: BTreeMap<usize, f32> = BTreeMap::new();
    for binding in &state.bindings {
        if key_down(binding.code, &table, focused, now, state.wheel_until) {
            for &(id, value) in &binding.targets {
                *values.entry(id).or_insert(0.0) += value;
            }
        }
    }

    // Held keys with a native binding go into the game's input queue on the
    // keyboard device's id: the host's keyboard path fills the keyboard table,
    // but the game's own keyboard device only sees events from the queue.
    let virt: Vec<u16> = state
        .native_codes
        .iter()
        .copied()
        .filter(|&c| key_down(c, &table, focused, now, state.wheel_until))
        .collect();
    native::push_virtual(base, &mut state.native, virt);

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
    // Interaction actions: send the held value through the game's own
    // per-action input entry so the game fires their listeners itself.
    for d in &drive {
        if d.cur == 0.0 || !state.native_actions.contains(&d.id) {
            continue;
        }
        match unsafe { native::send_action(base, d.id, d.state, d.cur) } {
            Ok(()) => {
                if state.native_sent.insert(d.id) {
                    log::line(&format!(
                        "native: action id {:#x} sent through the game's input entry",
                        d.id
                    ));
                }
            }
            Err(err) => {
                if state.native_sent.insert(d.id | 0x4000_0000) {
                    log::line(&format!("native: action id {:#x} not sent: {err}", d.id));
                }
            }
        }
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
}
