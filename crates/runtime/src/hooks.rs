//! Where falsekeys meets the game's own control actions.
//!
//! Ported from truekeys' `crates/controls/src/hooks.rs`
//! (https://github.com/FiveNine/truekeys, GPL-3.0) by FiveNine, cut down to
//! the action values and the pressed bit: the pad hooks, learning counters and
//! minigame detection of the full truekeys runtime are not part of this step.
//! truekeys is credited in NOTICE.
//!
//! **Action values.** An action keeps its input in rows of 48 bytes
//! (`state+0x8`, count at `state+0x4`, `state` = action+0xD0): `+0x4` the
//! value now, `+0xC` the value last frame. At the two call sites that fetch a
//! row the caller holds `state` in RDI; a thunk passes it on, and when
//! falsekeys drives that action the reader gets a copy of the row with our
//! value (the larger of ours and the real one). The pressed-bit reads
//! (`0x1407CCB90`) get the same treatment through [`digital_press`].
//!
//! **Per frame.** The game's input update (`0x141CB8E0`) is hooked at its one
//! call (`0x14223303A`). falsekeys' step runs right after it, once per game
//! frame, before the game reads this frame's actions. That timing matters:
//! the game keeps each action's value now and last frame, and a press is
//! "just pressed" for the one frame where they differ.
//!
//! Every branch site is checked against its stock `call rel32` / `jmp rel32`
//! before anything is written. A replacement out of a branch's reach (our
//! DLL may be mapped far from the game image) goes through a 14-byte jump
//! stub written into `int3` padding found through the image's exception
//! table (ported from truekeys' `crates/host/src/hook.rs`).

use core::cell::UnsafeCell;
use core::ffi::c_void;
use core::sync::atomic::{AtomicU32, AtomicU64, AtomicUsize, Ordering};

const ACTION_ROW_READ: u32 = 0x04DB_8680;
const ROW_READ_CURRENT: u32 = 0x04DB_8656;
const ROW_READ_PREVIOUS: u32 = 0x0501_BD26;
const ROW_READ_HISTORY: [u32; 5] = [0x004B_7E1E, 0x00B6_0186, 0x00B6_0298, 0x00BE_9C60, 0x043A_2526];

/// The input clock (ms) the game stamps history entries with.
pub const INPUT_CLOCK: usize = 0x09AB_1C74;
/// Entries in the mod's history ring per action (newest last).
pub const RING: usize = 8;
/// Input source the mod writes into rows (what the game itself uses for "none").
const SOURCE: u32 = 0x00F0_00FF;

const DIGITAL_PRESS: u32 = 0x007C_CB90;
const DIGITAL_CALLS: [u32; 39] = [
    0x0042_D83C, 0x0042_D967, 0x0042_D9C1, 0x0042_DA48, 0x0042_DAB0, 0x006A_C790, 0x007C_CB76, 0x0088_0687,
    0x0088_077F, 0x0094_F143, 0x0097_C28B, 0x00A2_5296, 0x00BC_11A5, 0x00BC_4EFB, 0x00CD_C8C9, 0x0159_56A5,
    0x0159_56DD, 0x018A_80BE, 0x018A_80FA, 0x018A_91F1, 0x0204_0C03, 0x0204_2A1A, 0x0204_2C24, 0x0204_2CF5,
    0x02EA_E375, 0x02FE_0F66, 0x0305_1B7E, 0x0305_1BBB, 0x0305_1ECF, 0x0305_1F07, 0x036A_C160, 0x036B_62B8,
    0x036C_3343, 0x0382_246F, 0x0430_D6A6, 0x0465_31C5, 0x0466_42D3, 0x0475_6414, 0x0475_6450,
];
const DIGITAL_JUMPS: [u32; 2] = [0x0223_DA40, 0x04AC_D9D5];
const HOLD_WATCH_CALL: u32 = 0x04FA_545A;

const INPUT_UPDATE: u32 = 0x041C_B8E0;
const INPUT_UPDATE_CALL: u32 = 0x0223_303A;

// Pad writers: the host's keyboard stand-in (VODKA/larp) writes the pad through
// these; falsekeys drops those writes so the host's stand-in keys (Y = Y, X = X,
// H = right-stick click, ...) no longer reach the game. The sites are the same
// ones truekeys hooks for its `host_pad` option.
const WRITE_BUTTON: u32 = 0x0439_EEB0;
const WRITE_TRIGGER: u32 = 0x0439_EEF0;
const WRITE_LEFT_STICK: u32 = 0x001F_EC90;
const WRITE_RIGHT_STICK: u32 = 0x020C_D2B0;
const BUTTON_CALLS: [u32; 14] = [
    0x007A_4339, 0x007A_4350, 0x007A_4364, 0x007A_4378, 0x007A_438C, 0x007A_43A0, 0x007A_43B4,
    0x007A_43CB, 0x007A_43E2, 0x007A_43F6, 0x007A_440A, 0x007A_4421, 0x007A_4438, 0x007A_444E,
];
const LEFT_TRIGGER_CALL: u32 = 0x007A_4494;
const RIGHT_TRIGGER_CALL: u32 = 0x007A_44DD;
const LEFT_STICK_CALL: u32 = 0x007A_4671;
const RIGHT_STICK_CALL: u32 = 0x007A_4689;

#[inline]
fn host_pad_dropped() -> bool {
    crate::native::host_pad_dropped()
}

unsafe extern "system" fn write_button(device: *mut u8, index: u32, raw: u32) {
    let base = BASE.load(Ordering::Relaxed);
    let w: unsafe extern "system" fn(*mut u8, u32, u32) =
        core::mem::transmute(base + WRITE_BUTTON as usize);
    w(device, index, if host_pad_dropped() { 0 } else { raw });
}

unsafe extern "system" fn write_trigger(device: *mut u8, axis: u32, raw: f32, dz: f32, limit: f32) {
    let base = BASE.load(Ordering::Relaxed);
    let w: unsafe extern "system" fn(*mut u8, u32, f32, f32, f32) =
        core::mem::transmute(base + WRITE_TRIGGER as usize);
    w(device, axis, if host_pad_dropped() { 0.0 } else { raw }, dz, limit);
}

unsafe extern "system" fn write_left_stick(device: *mut u8, x: f32, y: f32) {
    let base = BASE.load(Ordering::Relaxed);
    let w: unsafe extern "system" fn(*mut u8, f32, f32) =
        core::mem::transmute(base + WRITE_LEFT_STICK as usize);
    if host_pad_dropped() {
        w(device, 0.0, 0.0);
    } else {
        w(device, x, y);
    }
}

unsafe extern "system" fn write_right_stick(device: *mut u8, x: f32, y: f32) {
    let base = BASE.load(Ordering::Relaxed);
    let w: unsafe extern "system" fn(*mut u8, f32, f32) =
        core::mem::transmute(base + WRITE_RIGHT_STICK as usize);
    if host_pad_dropped() {
        w(device, 0.0, 0.0);
    } else {
        w(device, x, y);
    }
}

/// Actions in the game's table (ids index the counters).
pub const ACTIONS: usize = 0x35a;
pub const SLOTS: usize = 64;

static BASE: AtomicUsize = AtomicUsize::new(0);

// --- The driven actions, published once per tick -------------------------------------------

struct Slot {
    state: AtomicUsize,
    id: AtomicU32,
    cur: AtomicU32,
    prev: AtomicU32,
    /// History: (value bits << 32) | time, oldest first; `ring_n` used.
    ring: [AtomicU64; RING],
    ring_n: AtomicU32,
}

#[allow(clippy::declare_interior_mutable_const)]
const RZ: AtomicU64 = AtomicU64::new(0);
#[allow(clippy::declare_interior_mutable_const)]
const SLOT: Slot = Slot {
    state: AtomicUsize::new(0),
    id: AtomicU32::new(0),
    cur: AtomicU32::new(0),
    prev: AtomicU32::new(0),
    ring: [RZ; RING],
    ring_n: AtomicU32::new(0),
};
#[allow(clippy::declare_interior_mutable_const)]
const BANK: [Slot; SLOTS] = [SLOT; SLOTS];
static BANKS: [[Slot; SLOTS]; 2] = [BANK, BANK];
static COUNT: [AtomicUsize; 2] = [AtomicUsize::new(0), AtomicUsize::new(0)];
static LIVE: AtomicUsize = AtomicUsize::new(0);

/// One driven action: its state pointer (`action+0xD0`), id, value now, value
/// last tick, and the value changes (value, input-clock ms), oldest first.
pub struct Drive {
    pub state: usize,
    pub id: usize,
    pub cur: f32,
    pub prev: f32,
    pub history: Vec<(f32, u32)>,
}

/// Makes `list` what the game's readers see from now on.
pub fn publish(list: &[Drive]) {
    let next = 1 - LIVE.load(Ordering::Relaxed);
    let n = list.len().min(SLOTS);
    for (slot, d) in BANKS[next].iter().zip(list.iter().take(n)) {
        slot.state.store(d.state, Ordering::Relaxed);
        slot.id.store(d.id as u32, Ordering::Relaxed);
        slot.cur.store(d.cur.to_bits(), Ordering::Relaxed);
        slot.prev.store(d.prev.to_bits(), Ordering::Relaxed);
        let h = &d.history[d.history.len().saturating_sub(RING)..];
        for (r, &(v, t)) in slot.ring.iter().zip(h) {
            r.store((u64::from(v.to_bits()) << 32) | u64::from(t), Ordering::Relaxed);
        }
        slot.ring_n.store(h.len() as u32, Ordering::Relaxed);
    }
    COUNT[next].store(n, Ordering::Relaxed);
    LIVE.store(next, Ordering::Release);
}

#[inline]
fn find_slot(state: usize) -> Option<&'static Slot> {
    let b = LIVE.load(Ordering::Acquire);
    let n = COUNT[b].load(Ordering::Relaxed);
    BANKS[b][..n]
        .iter()
        .find(|slot| slot.state.load(Ordering::Relaxed) == state)
}

#[inline]
fn find(state: usize) -> Option<(usize, f32, f32)> {
    find_slot(state).map(|slot| {
        (
            slot.id.load(Ordering::Relaxed) as usize,
            f32::from_bits(slot.cur.load(Ordering::Relaxed)),
            f32::from_bits(slot.prev.load(Ordering::Relaxed)),
        )
    })
}

fn further(a: f32, b: f32) -> f32 {
    if b.abs() > a.abs() {
        b
    } else {
        a
    }
}

// --- Row reads -----------------------------------------------------------------------------

type Row = [u32; 12];
/// A row copy plus the history ring it points at.
#[repr(C)]
struct RowAndRing {
    row: Row,
    ring: [u32; 3 * (RING + 1)],
}
struct RowCell(UnsafeCell<RowAndRing>);
// SAFETY: each slot is written by one reader at a time (the ring hands out
// slots in turn) and read right after by the same game code.
unsafe impl Sync for RowCell {}
#[allow(clippy::declare_interior_mutable_const)]
const ROW: RowCell = RowCell(UnsafeCell::new(RowAndRing {
    row: [0; 12],
    ring: [0; 3 * (RING + 1)],
}));
static CELLS: [RowCell; 256] = [ROW; 256];
static CELL_AT: AtomicUsize = AtomicUsize::new(0);

#[unsafe(naked)]
unsafe extern "system" fn row_thunk_now(_: u32, _: *const Row, _: u32) -> *const Row {
    core::arch::naked_asm!("mov r9, rdi", "jmp {}", sym row_now);
}

#[unsafe(naked)]
unsafe extern "system" fn row_thunk_prev(_: u32, _: *const Row, _: u32) -> *const Row {
    core::arch::naked_asm!("mov r9, rdi", "jmp {}", sym row_prev);
}

#[unsafe(naked)]
unsafe extern "system" fn row_thunk_hist(_: u32, _: *const Row, _: u32) -> *const Row {
    core::arch::naked_asm!("mov r9, rsi", "jmp {}", sym row_hist);
}

unsafe extern "system" fn row_now(count: u32, rows: *const Row, index: u32, state: *const u8) -> *const Row {
    row(count, rows, index, state)
}
unsafe extern "system" fn row_prev(count: u32, rows: *const Row, index: u32, state: *const u8) -> *const Row {
    row(count, rows, index, state)
}
unsafe extern "system" fn row_hist(count: u32, rows: *const Row, index: u32, state: *const u8) -> *const Row {
    row(count, rows, index, state)
}

#[inline(always)]
unsafe fn row(count: u32, rows: *const Row, index: u32, state: *const u8) -> *const Row {
    let base = BASE.load(Ordering::Relaxed);
    let native: unsafe extern "system" fn(u32, *const Row, u32) -> *const Row =
        core::mem::transmute(base + ACTION_ROW_READ as usize);
    let original = native(count, rows, index);
    if index != 0 || original.is_null() || state.is_null() {
        return original;
    }
    let Some(slot) = find_slot(state as usize) else {
        return original;
    };
    let cur = f32::from_bits(slot.cur.load(Ordering::Relaxed));
    let prev = f32::from_bits(slot.prev.load(Ordering::Relaxed));
    let mut copy = original.read_unaligned();
    if cur != 0.0 {
        copy[0] = SOURCE;
    }
    copy[1] = further(f32::from_bits(copy[1]), cur).to_bits();
    if prev != 0.0 {
        copy[2] = SOURCE;
    }
    copy[3] = further(f32::from_bits(copy[3]), prev).to_bits();
    let cell = &CELLS[CELL_AT.fetch_add(1, Ordering::Relaxed) % CELLS.len()];
    let out = cell.0.get();
    // The mod's history ring: a 0 entry at time 0 (long ago), then the
    // changes, oldest first. Layout as the game's (row +0x18 capacity,
    // +0x1C count, +0x20 entries, +0x28 newest index; an entry is source,
    // value, time).
    let n = (slot.ring_n.load(Ordering::Relaxed) as usize).min(RING);
    let ring = &mut (*out).ring;
    ring[0] = SOURCE;
    ring[1] = 0;
    ring[2] = 0;
    for i in 0..n {
        let e = slot.ring[i].load(Ordering::Relaxed);
        ring[3 * (i + 1)] = SOURCE;
        ring[3 * (i + 1) + 1] = (e >> 32) as u32;
        ring[3 * (i + 1) + 2] = e as u32;
    }
    let ptr = ring.as_ptr() as u64;
    copy[6] = (RING + 1) as u32;
    copy[7] = (n + 1) as u32;
    copy[8] = ptr as u32;
    copy[9] = (ptr >> 32) as u32;
    copy[10] = n as u32;
    copy[11] = 0;
    (*out).row = copy;
    out.cast::<Row>().cast_const()
}

// --- Pressed bit ---------------------------------------------------------------------------

unsafe extern "system" fn digital_press(action: *const u8) -> bool {
    let base = BASE.load(Ordering::Relaxed);
    let native: unsafe extern "system" fn(*const u8) -> bool =
        core::mem::transmute(base + DIGITAL_PRESS as usize);
    if native(action) {
        return true;
    }
    if action.is_null() || action.add(0x158).read() & 2 == 0 {
        return false;
    }
    let state = action.add(0xD0);
    if state.add(0x45).read() != 1 || state.add(0x46).read() & 1 != 0 {
        return false;
    }
    match find(state as usize) {
        Some((_, cur, _)) if cur.abs() > 0.5 => true,
        _ => false,
    }
}

// --- Per-frame step ------------------------------------------------------------------------

static FRAME_HOOK: AtomicUsize = AtomicUsize::new(0);

pub fn set_frame_hook(f: Option<fn()>) {
    FRAME_HOOK.store(f.map_or(0, |f| f as usize), Ordering::Release);
}

unsafe extern "system" fn input_update() {
    let base = BASE.load(Ordering::Relaxed);
    let update: unsafe extern "system" fn() = core::mem::transmute(base + INPUT_UPDATE as usize);
    update();
    let hook = FRAME_HOOK.load(Ordering::Acquire);
    if hook != 0 {
        // SAFETY: FRAME_HOOK only ever holds a `fn()` (set_frame_hook).
        let f: fn() = core::mem::transmute(hook);
        f();
    }
}

// --- Branch redirects and jump stubs (from truekeys host hook.rs / hooks.rs) ---------------

/// Stubs written so far: (target, stub address).
static STUBS: std::sync::Mutex<Vec<(usize, usize)>> = std::sync::Mutex::new(Vec::new());
/// Where the search for padding goes on from (an entry of the game's function table).
static CURSOR: AtomicUsize = AtomicUsize::new(0);

/// The game's function table (exception directory: 12-byte entries of begin,
/// end, unwind RVA, sorted by begin), from the mapped headers.
unsafe fn function_table(base: usize) -> Option<(usize, usize)> {
    let nt = base + ((base + 0x3C) as *const u32).read_unaligned() as usize;
    let dir = nt + 0x18 + 112 + 8 * 3;
    let rva = (dir as *const u32).read_unaligned() as usize;
    let size = ((dir + 4) as *const u32).read_unaligned() as usize;
    (rva != 0 && size >= 24).then_some((base + rva, size / 12))
}

/// An address a `call` / `jmp rel32` at `at` can use to reach `to`: `to`
/// itself when it is within 2 GB, else a 14-byte `jmp [rip+0]; dq to` in the
/// game's code padding.
pub unsafe fn reach(base: usize, at: usize, to: usize) -> Option<usize> {
    if i32::try_from(to as i64 - (at as i64 + 5)).is_ok() {
        return Some(to);
    }
    let mut stubs = STUBS.lock().ok()?;
    if let Some(&(_, stub)) = stubs.iter().find(|&&(t, s)| t == to && s != 0) {
        return Some(stub);
    }
    if stubs.iter().filter(|&&(_, s)| s == 0).count() >= 64 {
        return None;
    }
    let (table, count) = function_table(base)?;
    let entry = |i: usize| {
        let e = table + 12 * i;
        (
            (e as *const u32).read_unaligned() as usize,
            ((e + 4) as *const u32).read_unaligned() as usize,
        )
    };
    let mut i = CURSOR.load(Ordering::Relaxed);
    let stub = loop {
        if i + 1 >= count {
            return None;
        }
        let (_, end) = entry(i);
        let (next, _) = entry(i + 1);
        i += 1;
        if next >= end + 14
            && core::slice::from_raw_parts((base + end) as *const u8, next - end)
                .iter()
                .all(|&b| b == 0xCC)
        {
            break base + end;
        }
    };
    CURSOR.store(i, Ordering::Relaxed);
    let mut bytes = [0xCCu8; 14];
    bytes[..6].copy_from_slice(&[0xFF, 0x25, 0, 0, 0, 0]);
    bytes[6..14].copy_from_slice(&(to as u64).to_le_bytes());
    if !crate::win::write_memory(stub, &bytes) {
        return None;
    }
    stubs.push((to, stub));
    crate::log::line(&format!(
        "hook: {to:#x} is out of a call's reach; through a jump at {stub:#x} in the game's code"
    ));
    Some(stub)
}

/// The target of the `opcode rel32` at `at`, if the opcode matches.
unsafe fn branch_target(at: usize, opcode: u8) -> Option<usize> {
    if (at as *const u8).read() != opcode {
        return None;
    }
    let rel = ((at + 1) as *const i32).read_unaligned();
    Some((at as i64 + 5 + i64::from(rel)) as usize)
}

/// Where a jump stub of [`reach`] at `at` goes, if it is one.
unsafe fn stub_to(at: usize) -> Option<usize> {
    let p = at as *const u8;
    (p.read() == 0xFF
        && p.add(1).read() == 0x25
        && ((at + 2) as *const u32).read_unaligned() == 0)
        .then(|| ((at + 6) as *const u64).read_unaligned() as usize)
}

/// Writes `opcode rel32` at `at` branching to `to`.
pub unsafe fn write_branch(at: usize, to: usize, opcode: u8) -> bool {
    let Ok(rel) = i32::try_from(to as i64 - (at as i64 + 5)) else {
        return false;
    };
    let mut bytes = [0u8; 5];
    bytes[0] = opcode;
    bytes[1..5].copy_from_slice(&rel.to_le_bytes());
    crate::win::write_memory(at, &bytes)
}

#[derive(Clone, Copy)]
struct CallSite {
    call_rva: u32,
    original_rva: u32,
    replacement: *const c_void,
}

#[derive(Clone, Copy)]
struct TailJumpSite {
    jump_rva: u32,
    original_rva: u32,
    replacement: *const c_void,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum HookStatus {
    Installed,
    AlreadyPatched,
}

unsafe fn redirect_with_tail_jumps(
    base: usize,
    size: usize,
    calls: &[CallSite],
    jumps: &[TailJumpSite],
) -> Result<HookStatus, String> {
    let sites = calls
        .iter()
        .map(|c| (c.call_rva, c.original_rva, c.replacement as usize, 0xE8u8))
        .chain(
            jumps
                .iter()
                .map(|j| (j.jump_rva, j.original_rva, j.replacement as usize, 0xE9u8)),
        );
    let mut todo = Vec::new();
    let mut already = 0;
    for (site, original, to, op) in sites {
        if site as usize + 5 > size {
            return Err(format!("site {site:#x} outside the image"));
        }
        let at = base + site as usize;
        match branch_target(at, op) {
            Some(t) if t == base + original as usize => todo.push((at, to, op)),
            Some(t) if t == to || stub_to(t) == Some(to) => already += 1,
            _ => {
                return Err(format!(
                    "site {site:#x} is not the stock {} to {original:#x}",
                    if op == 0xE8 { "call" } else { "jmp" }
                ))
            }
        }
    }
    if todo.is_empty() && already > 0 {
        return Ok(HookStatus::AlreadyPatched);
    }
    let mut reached = Vec::with_capacity(todo.len());
    for &(at, to, op) in &todo {
        match reach(base, at, to) {
            Some(r) => reached.push((at, r, op)),
            None => {
                return Err(format!(
                    "replacement {to:#x} out of reach of {at:#x}, and no jump stub could be placed"
                ))
            }
        }
    }
    for (at, to, op) in reached {
        if !write_branch(at, to, op) {
            return Err(format!("could not write the branch at {at:#x}"));
        }
    }
    Ok(HookStatus::Installed)
}

fn status(r: Result<HookStatus, String>) -> Result<(), String> {
    match r? {
        HookStatus::Installed => Ok(()),
        HookStatus::AlreadyPatched => Err(String::from("already redirected by another mod")),
    }
}

/// What got installed.
#[derive(Clone, Copy, Default, Debug)]
pub struct Installed {
    pub rows: bool,
    pub digital: bool,
    pub pad: bool,
    pub input: bool,
}

/// Installs the action-value, pressed-bit and input-update hooks. Each group
/// that fails is reported in `notes` and left out.
pub fn install(base: usize, size: usize, notes: &mut Vec<String>, frame: fn()) -> Installed {
    BASE.store(base, Ordering::Release);
    publish(&[]);
    set_frame_hook(Some(frame));
    let mut done = Installed::default();

    let h = |call_rva| CallSite {
        call_rva,
        original_rva: ACTION_ROW_READ,
        replacement: row_thunk_hist as *const c_void,
    };
    let row_sites = [
        CallSite {
            call_rva: ROW_READ_CURRENT,
            original_rva: ACTION_ROW_READ,
            replacement: row_thunk_now as *const c_void,
        },
        CallSite {
            call_rva: ROW_READ_PREVIOUS,
            original_rva: ACTION_ROW_READ,
            replacement: row_thunk_prev as *const c_void,
        },
        h(ROW_READ_HISTORY[0]),
        h(ROW_READ_HISTORY[1]),
        h(ROW_READ_HISTORY[2]),
        h(ROW_READ_HISTORY[3]),
        h(ROW_READ_HISTORY[4]),
    ];
    let mut calls: Vec<CallSite> = DIGITAL_CALLS
        .iter()
        .map(|&call_rva| CallSite {
            call_rva,
            original_rva: DIGITAL_PRESS,
            replacement: digital_press as *const c_void,
        })
        .collect();
    calls.push(CallSite {
        call_rva: HOLD_WATCH_CALL,
        original_rva: DIGITAL_PRESS,
        replacement: digital_press as *const c_void,
    });
    let jumps: Vec<TailJumpSite> = DIGITAL_JUMPS
        .iter()
        .map(|&jump_rva| TailJumpSite {
            jump_rva,
            original_rva: DIGITAL_PRESS,
            replacement: digital_press as *const c_void,
        })
        .collect();
    let mut pad_calls: Vec<CallSite> = BUTTON_CALLS
        .iter()
        .map(|&call_rva| CallSite {
            call_rva,
            original_rva: WRITE_BUTTON,
            replacement: write_button as *const c_void,
        })
        .collect();
    pad_calls.push(CallSite {
        call_rva: LEFT_TRIGGER_CALL,
        original_rva: WRITE_TRIGGER,
        replacement: write_trigger as *const c_void,
    });
    pad_calls.push(CallSite {
        call_rva: RIGHT_TRIGGER_CALL,
        original_rva: WRITE_TRIGGER,
        replacement: write_trigger as *const c_void,
    });
    pad_calls.push(CallSite {
        call_rva: LEFT_STICK_CALL,
        original_rva: WRITE_LEFT_STICK,
        replacement: write_left_stick as *const c_void,
    });
    pad_calls.push(CallSite {
        call_rva: RIGHT_STICK_CALL,
        original_rva: WRITE_RIGHT_STICK,
        replacement: write_right_stick as *const c_void,
    });
    let input = [CallSite {
        call_rva: INPUT_UPDATE_CALL,
        original_rva: INPUT_UPDATE,
        replacement: input_update as *const c_void,
    }];

    unsafe {
        match status(redirect_with_tail_jumps(base, size, &row_sites, &[])) {
            Ok(()) => done.rows = true,
            Err(e) => notes.push(format!("action value hooks: {e}")),
        }
        match status(redirect_with_tail_jumps(base, size, &calls, &jumps)) {
            Ok(()) => done.digital = true,
            Err(e) => notes.push(format!("pressed-bit hooks: {e}")),
        }
        match status(redirect_with_tail_jumps(base, size, &pad_calls, &[])) {
            Ok(()) => {
                done.pad = true;
                // Keyboard and mouse only: drop the host's stand-in pad input.
                crate::native::set_drop_host_pad(true);
            }
            Err(e) => notes.push(format!("pad hooks (host stand-in drop): {e}")),
        }
        match status(redirect_with_tail_jumps(base, size, &input, &[])) {
            Ok(()) => done.input = true,
            Err(e) => notes.push(format!("input update hook (per-frame step): {e}")),
        }
    }
    done
}

/// The player's control (its mapper at +0x2C0 is the one native keys bind into).
pub const PAD_ONE: usize = 0x0AB7_78D0;

/// The action object's state (`action+0xD0`) for action `id` in the player's
/// pad, if the current control scheme binds it.
pub unsafe fn action_state(base: usize, id: usize) -> Option<usize> {
    action_state_in(base, PAD_ONE, id)
}

pub unsafe fn action_state_in(base: usize, pad_rva: usize, id: usize) -> Option<usize> {
    const RESOLVE_ACTION: usize = 0x0501_BDD0;
    let pad = (base + pad_rva) as *const u8;
    let binding = 0x2A50 + 4 * id;
    let actions = pad.add(0x308).cast::<*const u8>().read_unaligned();
    let scheme = pad.add(0x2A45).read();
    let index = pad.add(binding).cast::<u16>().read_unaligned();
    let binding_scheme = pad.add(binding + 2).read();
    if actions.is_null() || index == 0 || binding_scheme == 0 {
        return None;
    }
    let resolve: unsafe extern "system" fn(*const u8, u8, u16, u8) -> *const u8 =
        core::mem::transmute(base + RESOLVE_ACTION);
    let a = resolve(actions, scheme, index, binding_scheme);
    (!a.is_null()).then(|| a as usize + 0xD0)
}
