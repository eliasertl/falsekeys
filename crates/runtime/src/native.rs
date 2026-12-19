//! Native key bindings: keys the game reads itself.
//!
//! Ported from truekeys' `crates/controls/src/lib.rs` (the KEYBIND block) and
//! `crates/controls/src/hooks.rs` (https://github.com/FiveNine/truekeys,
//! GPL-3.0) by FiveNine; see NOTICE.
//!
//! The game has a keyboard device it polls but never attaches to the player's
//! controls, and no action has a key in its bindings. Attaching the device
//! (`0x041C9310`) and pointing each action's mapping at a source list that
//! holds the key makes the game drive those actions itself, including the
//! context/interaction prompts that do not read the action value rows. The
//! list layout is `{u32, u32 count, entries*}`, each entry 12 bytes
//! `{source, second source (0xF000 = none), u32}`; the list is the same length
//! as the game's own list of that mapping because the game sizes per-source
//! arrays by the list's length.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicU32, Ordering};

use crate::hooks;
use crate::log;

const KEYBOARD_DEVICE: u32 = 0x09AB_1BC0;
const GET_DEVICE_ID: u32 = 0x0545_79F0;
const ATTACH_DEVICE: u32 = 0x041C_9310;
const MARK_ROUTING_DIRTY: u32 = 0x01BA_5250;
/// The player's mapper (also the owner passed to the game's input queue).
pub const MAPPER: u32 = 0x0AB7_7B90;
const ALLOC: u32 = 0x04D9_C140;
/// The game's "bindings changed" byte: while it is set, the input listener
/// registry (prompts and the like, filed by input source) is filed again from
/// the bindings. truekeys sets it when its binding lists change their sources.
const LISTENERS_STALE: usize = 0x0AB7_B151;
/// Frames the byte is set for after a change of sources, at most.
const RELISTEN_FRAMES: u8 = 30;
const PUSH_EVENT: u32 = 0x041C_94D0;
/// The game's per-action input entry (truekeys' `INPUT_ENTRY`), called by the
/// input update for each action. Ported from truekeys' `NATIVE` block.
const INPUT_ENTRY: u32 = 0x041C_BF80;

/// Whether the host's pad writes (VODKA/larp keyboard stand-in) are dropped.
static DROP_HOST_PAD: AtomicU32 = AtomicU32::new(0);

pub fn set_drop_host_pad(on: bool) {
    DROP_HOST_PAD.store(on as u32, Ordering::Relaxed);
}

pub fn host_pad_dropped() -> bool {
    DROP_HOST_PAD.load(Ordering::Relaxed) != 0
}

/// A plausible user-space pointer (not null, not -1, 8-byte aligned).
fn ptr_ok(p: usize) -> bool {
    p > 0x10000 && p < 0x7FFF_FFFF_0000 && p & 7 == 0
}

/// The action's current mapping objects (action+0x00: {cap, count, ptr}).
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

/// Points the action's mappings back at the game's lists (only mappings still
/// holding one of our lists). Returns whether anything changed.
unsafe fn restore_lists(base: usize, id: usize, lists: &[(usize, usize)]) -> bool {
    let mut changed = false;
    for m in mappings(base, id) {
        let cur = ((m + 0x10) as *const usize).read_unaligned();
        if let Some(&(_, orig)) = lists.iter().find(|&&(mine, _)| mine == cur) {
            ((m + 0x10) as *mut usize).write_unaligned(orig);
            changed = true;
        }
    }
    changed
}

/// Whether the player's mapper has the device attached. The mapper holds 8
/// device slots (0x30 bytes each, from mapper+0x2530), the device id byte at
/// +0x28 (0xFF: empty).
unsafe fn mapper_has_device(base: usize, dev: u8) -> bool {
    (0..8).any(|i| {
        ((base + MAPPER as usize + 0x2558 + 0x30 * i) as *const u8).read_volatile() == dev
    })
}

/// A key or mouse-button event put into the game's own input queue, on the
/// keyboard device's id. Ported from truekeys' `push_key`.
unsafe fn push_key(base: usize, dev: u8, code: u16, down: bool) {
    #[repr(C)]
    struct RawEvent {
        packed: u32,
        flags: u32,
        zero: u32,
        value: f32,
    }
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

/// Sends an action's value through the game's own per-action input entry: a
/// packet with the action's index, scheme and one (source, value) pair. The
/// game sets the value, history, flags and stamp itself and calls the
/// action's listeners (what makes interactions, cover, jump happen). The
/// source is the first entry of the action's live mapping source list in row
/// form (`source << 8 | 1`), as a real press writes it. Ported from truekeys'
/// `NATIVE` block.
pub unsafe fn send_action(base: usize, id: usize, state_ptr: usize, value: f32) -> Result<(), &'static str> {
    let pad = base + hooks::PAD_ONE;
    let binding = ((pad + 0x2A50 + 4 * id) as *const u32).read_unaligned();
    let index = (binding & 0xFFFF) as usize;
    let scheme = (binding >> 16) as u8;
    let array = ((pad + 0x308) as *const usize).read_unaligned();
    let action = state_ptr - 0xD0;
    if array == 0 || array + index * 0x160 != action {
        return Err("the action row is not at the binding's index");
    }
    let m = ((action + 0x10) as *const usize).read_unaligned();
    let list = if m > 0x10000 {
        ((m + 0x10) as *const usize).read_unaligned()
    } else {
        0
    };
    let entry = if list > 0x10000 {
        ((list + 8) as *const usize).read_unaligned()
    } else {
        0
    };
    let src = if entry > 0x10000 {
        ((entry as *const u32).read_unaligned() << 8) | 1
    } else {
        0x00F0_00FF
    };
    #[repr(C, align(16))]
    struct Packet([u8; 0x60]);
    let mut pk = Packet([0; 0x60]);
    let pair: [u32; 2] = [src, value.to_bits()];
    pk.0[0x18..0x1A].copy_from_slice(&(index as u16).to_le_bytes());
    pk.0[0x1A] = scheme;
    pk.0[0x2C..0x30].copy_from_slice(&1u32.to_le_bytes());
    pk.0[0x30..0x38].copy_from_slice(&(pair.as_ptr() as u64).to_le_bytes());
    let send: unsafe extern "system" fn(*mut u8, u32) =
        core::mem::transmute(base + INPUT_ENTRY as usize);
    send(pk.0.as_mut_ptr(), 1);
    Ok(())
}

/// Pushes mouse buttons and extended keys that have a native binding into the
/// game's input queue, so the game's keyboard device sees them (its keyboard
/// table lacks them or stores them as numpad keys). Ported from truekeys.
pub fn push_virtual(base: usize, native: &mut Native, mut held: Vec<u16>) {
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
    }
    native.virt_down = held;
}

/// The native bindings in place in the game.
pub struct Native {
    /// Game action id -> (key code, [(our list, the game's list it replaced)]).
    keybound: BTreeMap<usize, (u16, Vec<(usize, usize)>)>,
    /// The keyboard device's id (32 or more: not registered yet).
    pub kb_dev: u8,
    /// Action ids already reported as having no mapping in this control scheme.
    warned: BTreeSet<usize>,
    unregistered_logged: bool,
    /// Frames left to tell the game its input listeners are stale.
    relisten: u8,
    /// Codes currently pushed into the game's input queue.
    pub virt_down: Vec<u16>,
}

impl Default for Native {
    fn default() -> Self {
        Native {
            keybound: BTreeMap::new(),
            kb_dev: 0xFF,
            warned: BTreeSet::new(),
            unregistered_logged: false,
            relisten: 0,
            virt_down: Vec::new(),
        }
    }
}

impl Native {
    /// Applies `want` (game action id -> key code): attaches the game's
    /// keyboard device when it is not attached, restores actions that are no
    /// longer wanted or whose key changed, and points each wanted action's
    /// mapping at our own source list. Marks the routing dirty when anything
    /// changed. Ported from truekeys' KEYBIND block.
    pub fn apply(&mut self, base: usize, want: &BTreeMap<usize, u16>) {
        unsafe {
            self.apply_unsafe(base, want);
        }
    }

    unsafe fn apply_unsafe(&mut self, base: usize, want: &BTreeMap<usize, u16>) {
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
            .filter(|(id, b)| want.get(id) != Some(&b.0))
            .map(|(id, _)| *id)
            .collect();
        for id in stale {
            if let Some((_, lists)) = self.keybound.remove(&id) {
                if restore_lists(base, id, &lists) {
                    changed = true;
                }
            }
        }

        // Not while the game has a full rebind pending (it would replace the
        // mappings).
        let rebind_pending = ((base + MAPPER as usize + 0x2788) as *const u8).read_volatile() != 0;
        if !rebind_pending {
            for (&id, &key) in want {
                let maps = mappings(base, id);
                if maps.is_empty() {
                    if self.warned.insert(id) {
                        log::line(&format!(
                            "native: action id {id:#x} has no mapping in this control scheme; skipped"
                        ));
                    }
                    continue;
                }
                let known = self.keybound.contains_key(&id);
                let rec = self.keybound.entry(id).or_insert((key, Vec::new()));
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
                    let alloc_fn: unsafe extern "system" fn(usize, usize) -> usize =
                        core::mem::transmute(base + ALLOC as usize);
                    let list = alloc_fn(8, 0x10 + 12 * count + 4);
                    if !ptr_ok(list) {
                        continue;
                    }
                    (list as *mut u32).write_unaligned(count as u32);
                    ((list + 4) as *mut u32).write_unaligned(count as u32);
                    ((list + 8) as *mut usize).write_unaligned(list + 0x10);
                    for i in 0..count {
                        let third =
                            ((entries + 12 * i + 8) as *const u32).read_unaligned();
                        ((list + 0x10 + 12 * i) as *mut [u32; 3])
                            .write_unaligned([u32::from(key), 0xF000, third]);
                    }
                    ((m + 0x10) as *mut usize).write_unaligned(list);
                    rec.1.push((list, cur));
                    changed = true;
                    if known {
                        again += 1;
                    } else {
                        fresh += 1;
                    }
                }
            }
        }

        if changed {
            let mark: unsafe extern "system" fn(usize) =
                core::mem::transmute(base + MARK_ROUTING_DIRTY as usize);
            mark(base + MAPPER as usize);
            log::line(&format!(
                "native: {fresh} action(s) bound to keys, {again} bound again; routing marked for rebuild"
            ));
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
}
