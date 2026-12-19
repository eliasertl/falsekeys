//! Native key bindings: keys the game reads itself.
//!
//! Ported from truekeys' `crates/controls/src/lib.rs` (the KEYBIND block and
//! `push_key`) and `crates/controls/src/hooks.rs`
//! (https://github.com/FiveNine/truekeys, GPL-3.0) by FiveNine; see NOTICE.
//!
//! The game has a keyboard device it polls but never attaches to the player's
//! controls, and no action has a key in its bindings. Attaching the device
//! (`0x041C9310`) and pointing an action's mapping at a source list that holds
//! a key makes the game drive that action itself. The list layout is
//! `{u32, u32 count, entries*}`, each entry 12 bytes
//! `{source, second source (0xF000 = none), u32}`; the list is the same length
//! as the game's own list of that mapping because the game sizes per-source
//! arrays by the list's length.
//!
//! The game only emits key events from its keyboard device when the two
//! keyboard state buffers differ. VODKA's keyboard stand-in keeps them equal,
//! so falsekeys queues the key edges itself, as truekeys does (`push_key`):
//! a key-down event when the action starts and a key-up event when it ends.
//! The actions and their keys are truekeys' `[native]` on-foot entries: the
//! keys truekeys binds the on-foot groups to (Space, F, Mouse1, ...) and its
//! spare keys F17 to F24. falsekeys queues every key edge itself, so it can
//! use the same codes without a physical key carrying them; a two-key action
//! (focus mode: Caps Lock and F14, as the pad's L3 + R3) fills its first
//! entry with the first key and the rest with the second (truekeys' combo
//! rule).
//!
//! The game's input listeners (prompts and the like) are filed by input
//! source. The "Y OPEN" / "Y CLOSE" style prompts watch the pad's Y button
//! (source 0x3004 on pad device 1) itself, so no action list can move them to
//! a key: while a Y action is wanted (ENTER for vehicles; CONTEXT, CONTEXT_Y
//! and the other Y interactions for the interact key), falsekeys also holds
//! that pad-Y source in the game's input queue. The prompt then answers the
//! key like the pad button.

use std::collections::BTreeMap;

use crate::hooks;
use crate::log;

const KEYBOARD_DEVICE: u32 = 0x09AB_1BC0;
const GET_DEVICE_ID: u32 = 0x0545_79F0;
const ATTACH_DEVICE: u32 = 0x041C_9310;
const MARK_ROUTING_DIRTY: u32 = 0x01BA_5250;
/// The player's mapper (also the owner passed to the game's input queue).
const MAPPER: u32 = 0x0AB7_7B90;
const ALLOC: u32 = 0x04D9_C140;
/// The game's "bindings changed" byte: while it is set, the input listener
/// registry (prompts and the like, filed by input source) is filed again from
/// the bindings.
const LISTENERS_STALE: usize = 0x0AB7_B151;
/// Frames the byte is set for after a change of sources, at most.
const RELISTEN_FRAMES: u8 = 30;
/// The wheel's native key (OPEN_WHEEL_MENU's key, 0x09) and the pad source of
/// its hidden LB hold mapping.
const WHEEL_KEY: u16 = 0x09;
const WHEEL_SOURCE: u32 = 0x3008;
/// The game's own input queue handler (truekeys' `push_key`).
const PUSH_EVENT: u32 = 0x041C_94D0;
/// The pad's Y button: source 0x3004 on the pad device (1). The "Y OPEN"
/// style prompts listen on this pad source itself, not on an action's sources,
/// so a prompt answers a pad-Y event even when every action it could stand for
/// has a keyboard source.
const PAD_DEV: u8 = 1;
const PAD_Y: u16 = 0x3004;

/// A plausible user-space pointer (not null, not -1, 8-byte aligned).
fn ptr_ok(p: usize) -> bool {
    p > 0x10000 && p < 0x7FFF_FFFF_0000 && p & 7 == 0
}

/// An action's current mapping objects (action+0x00: {cap, count, ptr}).
unsafe fn mappings(base: usize, id: usize) -> Vec<usize> {
    let Some(st) = hooks::action_state(base, id) else {
        return Vec::new();
    };
    let action = st - 0xD0;
    let count = ((action + 4) as *const u32).read_unaligned() as usize;
    let array = ((action + 8) as *const usize).read_unaligned();
    if count == 0 || count > 8 || !ptr_ok(array) {
        return Vec::new();
    }
    (0..count)
        .map(|i| ((array + 8 * i) as *const usize).read_unaligned())
        .filter(|&m| ptr_ok(m))
        .collect()
}

/// Whether the player's mapper has the device attached. The mapper holds 8
/// device slots (0x30 bytes each, from mapper+0x2530), the device id byte at
/// +0x28 (0xFF: empty).
unsafe fn mapper_has_device(base: usize, dev: u8) -> bool {
    (0..8).any(|i| {
        ((base + MAPPER as usize + 0x2558 + 0x30 * i) as *const u8).read_volatile() == dev
    })
}

/// A key event put into the game's own input queue (0x041C94D0): source = the
/// key code (keyboard category), on the keyboard device's id. Ported from
/// truekeys' `push_key`.
#[repr(C)]
struct RawEvent {
    packed: u32,
    flags: u32,
    zero: u32,
    value: f32,
}

unsafe fn push_source(base: usize, dev: u8, code: u16, down: bool) {
    let ev = RawEvent {
        packed: (u32::from(code) << 8) | u32::from(dev),
        flags: if down { 7 } else { 11 },
        zero: 0,
        value: if down { 1.0 } else { 0.0 },
    };
    let push: unsafe extern "system" fn(usize, *const RawEvent) =
        core::mem::transmute(base + PUSH_EVENT as usize);
    push(base + MAPPER as usize, &ev);
}

unsafe fn push_key(base: usize, dev: u8, code: u16, down: bool) {
    push_source(base, dev, code, down);
}

/// The native bindings in place in the game.
pub struct Native {
    /// Game action id -> ((key code, second key code), [(our list, the game's
    /// list it replaced)]).
    keybound: BTreeMap<usize, ((u16, u16), Vec<(usize, usize)>)>,
    /// Source lists allocated so far, keyed by (key, second key, third
    /// fields): the game rebuilds the mappings now and then, and the same list
    /// can be put back without allocating another one.
    lists: BTreeMap<(u16, u16, Vec<u32>), usize>,
    /// The keyboard device's id (32 or more: not registered yet).
    pub kb_dev: u8,
    /// How many wanted actions had no mapping in this control scheme the last
    /// time this was logged (0: all of them have one).
    unpapped_logged: usize,
    unregistered_logged: bool,
    /// Frames left to tell the game its input listeners are stale.
    relisten: u8,
    /// Codes currently pushed into the game's input queue.
    virt_down: Vec<u16>,
    /// Whether the pad-Y button is currently held in the game's input queue.
    pad_y_down: bool,
    /// Rebind events seen so far (for logs).
    rebinds: u32,
    /// Hidden mappings outside the action table (the wheel's LB hold), caught
    /// by the source lookup hook and rebound to the wheel key: (mapping, our
    /// list).
    hidden: Vec<(usize, usize)>,
    /// Mapping and source-list pairs already looked at: a mapping the game
    /// puts its own list back on is caught again and rebound again.
    lookup_seen: Vec<(usize, usize)>,
}

impl Default for Native {
    fn default() -> Self {
        Native {
            keybound: BTreeMap::new(),
            lists: BTreeMap::new(),
            kb_dev: 0xFF,
            unpapped_logged: 0,
            unregistered_logged: false,
            relisten: 0,
            virt_down: Vec::new(),
            pad_y_down: false,
            rebinds: 0,
            hidden: Vec::new(),
            lookup_seen: Vec::new(),
        }
    }
}

impl Native {
    /// Applies `want` (game action id -> (key code, second key code, context)): attaches
    /// the game's keyboard device when it is not attached, restores actions
    /// that are no longer wanted or whose key changed, and points each wanted
    /// action's mapping at a source list that holds the keys. Marks the routing
    /// dirty when anything changed. Ported from truekeys' KEYBIND block.
    pub fn apply(&mut self, base: usize, want: &BTreeMap<usize, (u16, u16, u8)>) {
        unsafe {
            self.apply_unsafe(base, want);
        }
    }

    unsafe fn apply_unsafe(&mut self, base: usize, want: &BTreeMap<usize, (u16, u16, u8)>) {
        if base == 0 {
            return;
        }
        let mut changed = false;
        let mut fresh = 0u32;
        let mut again = 0u32;

        // Attach the game's keyboard device to the player's mapper. The game
        // can take it off again (for example on a user change), so this is
        // checked every frame.
        if !want.is_empty() {
            let get_id: unsafe extern "system" fn(usize) -> u8 =
                core::mem::transmute(base + GET_DEVICE_ID as usize);
            let dev = get_id(base + KEYBOARD_DEVICE as usize);
            if dev < 32 && !mapper_has_device(base, dev) {
                let attach: unsafe extern "system" fn(u8) =
                    core::mem::transmute(base + ATTACH_DEVICE as usize);
                attach(dev);
                let again_attach = self.kb_dev < 32;
                self.kb_dev = dev;
                changed = true;
                log::line(&format!(
                    "native: keyboard device id {dev} attached {}to the player's mapper",
                    if again_attach { "again " } else { "" }
                ));
            } else if dev >= 32 && !self.unregistered_logged {
                self.unregistered_logged = true;
                log::line(&format!(
                    "native: keyboard device id {dev} is not registered yet, not attached (tried again each frame)"
                ));
            }
        }

        // Undo actions no longer wanted, or whose key changed.
        let stale: Vec<usize> = self
            .keybound
            .iter()
            .filter(|(id, b)| want.get(id).map(|&(k, s, _)| (k, s)) != Some(b.0))
            .map(|(id, _)| *id)
            .collect();
        for id in stale {
            if let Some((_, lists)) = self.keybound.remove(&id) {
                for m in mappings(base, id) {
                    let cur = ((m + 0x10) as *const usize).read_unaligned();
                    if let Some(&(_, orig)) = lists.iter().find(|&&(mine, _)| mine == cur) {
                        ((m + 0x10) as *mut usize).write_unaligned(orig);
                        changed = true;
                    }
                }
            }
        }

        // Not while the game has a full rebind pending (it would replace the
        // mappings).
        let rebind_pending = ((base + MAPPER as usize + 0x2788) as *const u8).read_volatile() != 0;
        let mut unpapped = 0usize;
        if !rebind_pending {
            for (&id, &(key, second, _)) in want {
                let maps = mappings(base, id);
                if maps.is_empty() {
                    unpapped += 1;
                    continue;
                }
                let known = self.keybound.contains_key(&id);
                let rec = self.keybound.entry(id).or_insert(((key, second), Vec::new()));
                for m in maps {
                    let cur = ((m + 0x10) as *const usize).read_unaligned();
                    if rec.1.iter().any(|&(mine, _)| mine == cur) {
                        continue;
                    }
                    if !ptr_ok(cur) {
                        continue;
                    }
                    let count = ((cur + 4) as *const u32).read_unaligned() as usize;
                    let entries = ((cur + 8) as *const usize).read_unaligned();
                    if count == 0 || count > 4 || !ptr_ok(entries) {
                        continue;
                    }
                    let mut thirds = Vec::with_capacity(count);
                    for i in 0..count {
                        thirds.push(((entries + 12 * i + 8) as *const u32).read_unaligned());
                    }
                    let list = match self.lists.get(&(key, second, thirds.clone())) {
                        Some(&list) => list,
                        None => {
                            let alloc_fn: unsafe extern "system" fn(usize, usize) -> usize =
                                core::mem::transmute(base + ALLOC as usize);
                            let list = alloc_fn(8, 0x10 + 12 * count + 4);
                            if !ptr_ok(list) {
                                continue;
                            }
                            (list as *mut u32).write_unaligned(count as u32);
                            ((list + 4) as *mut u32).write_unaligned(count as u32);
                            ((list + 8) as *mut usize).write_unaligned(list + 0x10);
                            for (i, &third) in thirds.iter().enumerate() {
                                let kc = if i == 0 { key } else { second };
                                ((list + 0x10 + 12 * i) as *mut [u32; 3])
                                    .write_unaligned([u32::from(kc), 0xF000, third]);
                            }
                            self.lists.insert((key, second, thirds), list);
                            list
                        }
                    };
                    ((m + 0x10) as *mut usize).write_unaligned(list);
                    // Keep the game's list to restore when this action is no
                    // longer wanted: the mapping's current list is the stock
                    // one (ours was not there, or the game rebuilt it).
                    if let Some(entry) = rec.1.iter_mut().find(|(mine, _)| *mine == list) {
                        entry.1 = cur;
                    } else {
                        rec.1.push((list, cur));
                    }
                    changed = true;
                    if known {
                        again += 1;
                    } else {
                        fresh += 1;
                    }
                }
            }
            if unpapped > 0 && self.unpapped_logged != unpapped {
                log::line(&format!(
                    "native: {unpapped} action(s) have no mapping in this control scheme yet; skipped (tried again each frame)"
                ));
            }
            self.unpapped_logged = unpapped;
        }

        if changed {
            self.rebinds += 1;
            let mark: unsafe extern "system" fn(usize) =
                core::mem::transmute(base + MARK_ROUTING_DIRTY as usize);
            mark(base + MAPPER as usize);
            if self.rebinds <= 8 || fresh > 0 {
                log::line(&format!(
                    "native: {fresh} action(s) bound to keys, {again} bound again; routing marked for rebuild (change {})",
                    self.rebinds
                ));
            }
            self.relisten = RELISTEN_FRAMES;
        }
        // The game's listeners are filed by input source: it files them again
        // until the routing is rebuilt, then two more frames.
        if self.relisten != 0 {
            ((base + LISTENERS_STALE) as *mut u8).write_volatile(1);
            let dirty = ((base + MAPPER as usize + 0x2787) as *const u8).read_volatile() != 0;
            self.relisten = if dirty {
                self.relisten.saturating_sub(1)
            } else {
                self.relisten.min(2).saturating_sub(1)
            };
        }
    }

    /// Rebinds hidden mappings the source lookup hook caught (truekeys'
    /// slow_tick catch block, its WHEELMAP): the weapon wheel stays open
    /// while a press mapping of its own input context holds, and that mapping
    /// (binding 0x202B5, source LB 0x3008) is not in the player's action
    /// table. LB-only mappings go to the wheel's native key, so a held wheel
    /// key holds them too.
    pub fn catch_hidden(&mut self, base: usize) {
        let caught = hooks::take_caught();
        if caught.is_empty() || base == 0 {
            return;
        }
        unsafe {
            for m in caught {
                let binding = ((m + 0x18) as *const u32).read_unaligned();
                let cur = ((m + 0x10) as *const usize).read_unaligned();
                if self.hidden.iter().any(|&(mm, mine)| mm == m && mine == cur)
                    || self.lookup_seen.contains(&(m, cur))
                {
                    continue;
                }
                if self.lookup_seen.len() < 256 {
                    self.lookup_seen.push((m, cur));
                }
                let mut srcs = Vec::new();
                let mut thirds = Vec::new();
                let mut count = 0usize;
                if ptr_ok(cur) {
                    count = ((cur + 4) as *const u32).read_unaligned() as usize;
                    let entries = ((cur + 8) as *const usize).read_unaligned();
                    if count > 0 && count <= 8 && ptr_ok(entries) {
                        for i in 0..count {
                            srcs.push(((entries + 12 * i) as *const u32).read_unaligned());
                            thirds.push(((entries + 12 * i + 8) as *const u32).read_unaligned());
                        }
                    }
                }
                let only_lb = !srcs.is_empty() && srcs.iter().all(|&s| s == WHEEL_SOURCE);
                if !only_lb || count > 4 {
                    log::line(&format!(
                        "native: hidden mapping {m:#x} binding {binding:x} sources {srcs:x?}: left alone"
                    ));
                    continue;
                }
                let key = (WHEEL_KEY, WHEEL_KEY, thirds);
                let list = match self.lists.get(&key) {
                    Some(&list) => list,
                    None => {
                        let alloc_fn: unsafe extern "system" fn(usize, usize) -> usize =
                            core::mem::transmute(base + ALLOC as usize);
                        let list = alloc_fn(8, 0x10 + 12 * count + 4);
                        if !ptr_ok(list) {
                            continue;
                        }
                        (list as *mut u32).write_unaligned(count as u32);
                        ((list + 4) as *mut u32).write_unaligned(count as u32);
                        ((list + 8) as *mut usize).write_unaligned(list + 0x10);
                        for (i, &third) in key.2.iter().enumerate() {
                            ((list + 0x10 + 12 * i) as *mut [u32; 3])
                                .write_unaligned([u32::from(WHEEL_KEY), 0xF000, third]);
                        }
                        self.lists.insert(key, list);
                        list
                    }
                };
                ((m + 0x10) as *mut usize).write_unaligned(list);
                if let Some(entry) = self.hidden.iter_mut().find(|(mm, _)| *mm == m) {
                    entry.1 = list;
                } else {
                    self.hidden.push((m, list));
                }
                let mark: unsafe extern "system" fn(usize) =
                    core::mem::transmute(base + MARK_ROUTING_DIRTY as usize);
                mark(base + MAPPER as usize);
                self.relisten = RELISTEN_FRAMES;
                log::line(&format!(
                    "native: WHEELMAP mapping {m:#x} binding {binding:x} sources {srcs:x?}: rebound to key {WHEEL_KEY:#x}"
                ));
            }
        }
    }
}

/// Pushes the edge events for the native keys that should be held now (and the
/// release events for those that were held before), and holds the pad's Y
/// button while `pad_y` is set. Ported from truekeys.
pub fn push_keys(base: usize, native: &mut Native, mut held: Vec<u16>, pad_y: bool) {
    if native.kb_dev >= 32 {
        return;
    }
    held.sort_unstable();
    held.dedup();
    unsafe {
        for &c in &held {
            if !native.virt_down.contains(&c) {
                push_key(base, native.kb_dev, c, true);
            }
        }
        for &c in &native.virt_down {
            if !held.contains(&c) {
                push_key(base, native.kb_dev, c, false);
            }
        }
        if pad_y != native.pad_y_down {
            push_source(base, PAD_DEV, PAD_Y, pad_y);
            native.pad_y_down = pad_y;
        }
    }
    native.virt_down = held;
}
