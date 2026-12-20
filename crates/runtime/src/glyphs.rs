//! Keycap prompts for the NPC interaction replies (Greet on E, Taunt on F).
//!
//! Ported in part from truekeys' `crates/runtime/src/glyphs.rs`
//! (https://github.com/FiveNine/truekeys, GPL-3.0; see NOTICE). The game has
//! no picture for an action bound to a keyboard key, so truekeys gives such
//! prompts a keycap from its own icon library (built from CC0 Kenney "Input
//! Prompts" pictures and its keycap glyphs by `tools/build_icon_library.py`).
//! falsekeys embeds that library (`assets/input_icons_truekeys.gfx`) and
//! answers the UI's `input_icons.gfx` lookup with it. Only the four NPC reply
//! actions that falsekeys binds natively get a keycap here (E and F); every
//! other prompt keeps the game's own icon.
//!
//! Hooks (same build as the rest of falsekeys):
//! - the UI file lookup `0x141A30100` (called at `0x141A300B0`) -> our library;
//! - the token resolver `0x145B6C900` (called at `0x141BE3E06`, `0x141BE4755`);
//! - the icon source `0x141D87150` (vtable slot `0x1462F3370`);
//! - the hint widget's update `0x140591980` (called at `0x1458C95A6`): a hint
//!   with a token and no icons is marked for re-measure and rebuild, so the
//!   game asks for the icon again and gets our keycap.

use core::ffi::c_void;
use core::sync::atomic::{AtomicUsize, Ordering};

use crate::game;
use crate::win;

pub const UI_FIND_CALL: u32 = 0x01A3_00B0;
pub const UI_FIND: u32 = 0x01A3_0100;
pub const ICON_RESOLVE: u32 = 0x05B6_C900;
pub const ICON_RESOLVE_CALLS: [u32; 2] = [0x01BE_3E06, 0x01BE_4755];
pub const ICON_SOURCE: u32 = 0x01D8_7150;
pub const ICON_SOURCE_SLOT: u32 = 0x062F_3370;
pub const HINT_PRE_UPDATE: u32 = 0x0059_1980;
pub const HINT_PRE_UPDATE_CALL: u32 = 0x058C_95A6;
const UI_MARK_DIRTY: u32 = 0x0076_C100;

/// The library's keycap icon numbers (glyphs.bin order: A = 1000 + 0).
const KEYCAP_E: u32 = 1004;
const KEYCAP_F: u32 = 1005;

static LIB: &[u8] = include_bytes!("../assets/input_icons_truekeys.gfx");
static URL: std::sync::OnceLock<Vec<u8>> = std::sync::OnceLock::new();
static BASE: AtomicUsize = AtomicUsize::new(0);

/// The memory: path of our icon library (null terminated), made once.
fn url() -> *const u8 {
    let v = URL.get_or_init(|| {
        let mut s = format!(
            "memory:${:016X},{},0:falsekeys_input_icons",
            LIB.as_ptr() as usize,
            LIB.len()
        )
        .into_bytes();
        s.push(0);
        s
    });
    v.as_ptr()
}

/// The keycap icon for a prompt token, if it is one of the NPC reply actions.
fn keycap_for_token(text: &str) -> Option<u32> {
    let t = text.to_ascii_uppercase();
    // The token names (INPUT_INTERACT_LOCKON_POS...) or their hashes (INPUTHC_0x...).
    if t.contains("INTERACT_LOCKON_NEG") || t.contains("INTERACT_NEG") || t.contains("26A18F47") || t.contains("424BD2D2") {
        return Some(KEYCAP_F);
    }
    if t.contains("INTERACT_LOCKON_POS") || t.contains("INTERACT_POS") || t.contains("F63A17F9") || t.contains("F6BB7378") {
        return Some(KEYCAP_E);
    }
    None
}

/// Reads a C string (at most `max` bytes) through the fault-free reader.
unsafe fn c_text(p: *const u8, max: usize) -> String {
    let mut out = Vec::new();
    for i in 0..max {
        if !game::readable(p as usize + i, 1) {
            break;
        }
        let b = *p.add(i);
        if b == 0 {
            break;
        }
        out.push(b);
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn write_keycap(list: *mut u32, cap: u32) {
    unsafe {
        list.write(cap);
        (list as *mut u8).add(0x18).cast::<u32>().write(1);
        (list as *mut u8).add(0x1C).cast::<u32>().write(5);
    }
}

pub unsafe extern "system" fn ui_find(registry: usize, name: *const u8) -> *const u8 {
    let base = BASE.load(Ordering::Relaxed);
    let original: unsafe extern "system" fn(usize, *const u8) -> *const u8 =
        core::mem::transmute(base + UI_FIND as usize);
    let r = original(registry, name);
    if name.is_null() {
        return r;
    }
    if c_text(name, 120) == "input_icons.gfx" {
        let u = url();
        if u != r as *const u8 {
            crate::log::line("keycaps: input_icons.gfx answered with the keycap library");
        }
        return u;
    }
    r
}

pub unsafe extern "system" fn icon_resolve(this: usize, token: *const u8, list: *mut u32) -> u8 {
    let base = BASE.load(Ordering::Relaxed);
    let original: unsafe extern "system" fn(usize, *const u8, *mut u32) -> u8 =
        core::mem::transmute(base + ICON_RESOLVE as usize);
    let r = original(this, token, list);
    if token.is_null() || list.is_null() {
        return r;
    }
    let text = c_text(token, 96);
    if let Some(cap) = keycap_for_token(&text) {
        write_keycap(list, cap);
        return 1;
    }
    r
}

#[allow(clippy::too_many_arguments)]
unsafe extern "system" fn icon_source(
    this: usize,
    name: *const u8,
    len: usize,
    list: *mut u32,
    a: usize,
    b: usize,
    c: usize,
    d: usize,
    e: usize,
    f: usize,
    g: usize,
) -> i32 {
    let base = BASE.load(Ordering::Relaxed);
    type F = unsafe extern "system" fn(
        usize, *const u8, usize, *mut u32, usize, usize, usize, usize, usize, usize, usize,
    ) -> i32;
    let original: F = core::mem::transmute(base + ICON_SOURCE as usize);
    let n = original(this, name, len, list, a, b, c, d, e, f, g);
    if name.is_null() || list.is_null() {
        return n;
    }
    let text = c_text(name, 96);
    if let Some(cap) = keycap_for_token(&text) {
        write_keycap(list, cap);
        return 1;
    }
    n
}

/// Marks a hint widget for re-measure / rebuild when it has a token but no
/// icons, at most once a second per widget.
unsafe fn nudge_hint(w: usize, now: u64) -> bool {
    use std::sync::OnceLock;
    static HINTS: OnceLock<std::sync::Mutex<Vec<(usize, u64)>>> = OnceLock::new();
    let Ok(mut seen) = HINTS.get_or_init(|| std::sync::Mutex::new(Vec::new())).try_lock() else {
        return false;
    };
    if seen.len() > 256 {
        seen.clear();
    }
    match seen.iter_mut().find(|e| e.0 == w) {
        Some(e) => {
            if now.saturating_sub(e.1) < 1000 {
                return false;
            }
            e.1 = now;
        }
        None => seen.push((w, now)),
    }
    let base = BASE.load(Ordering::Relaxed);
    let mark: unsafe extern "system" fn(usize, u32) = core::mem::transmute(base + UI_MARK_DIRTY as usize);
    mark(w, 0x400);
    mark(w, 0x200);
    true
}

pub unsafe extern "system" fn hint_pre_update(w: usize, b: usize) -> u64 {
    let base = BASE.load(Ordering::Relaxed);
    let original: unsafe extern "system" fn(usize, usize) -> u64 =
        core::mem::transmute(base + HINT_PRE_UPDATE as usize);
    let r = original(w, b);
    if w == 0 {
        return r;
    }
    // Widget: token C string at +0x160, flags +0x14C, icon count +0x1C8.
    let flags = (w as *const u8).add(0x14C).cast::<u32>().read_unaligned();
    let count = (w as *const u8).add(0x1C8).cast::<i32>().read_unaligned();
    if flags & 0x600 != 0 || count != 0 || flags & 2 != 0 {
        return r;
    }
    let tok_p = (w as *const u8).add(0x160).cast::<usize>().read_unaligned();
    if tok_p < 0x10000 || !game::readable(tok_p, 1) {
        return r;
    }
    let tok = c_text(tok_p as *const u8, 96);
    let name = tok.trim_start_matches('~');
    if !name.starts_with("INPUT") || keycap_for_token(name).is_none() {
        return r;
    }
    let now = win::now_ms();
    if nudge_hint(w, now) {
        crate::log::line(&format!("keycaps: hint {tok:?} has no icons; marked for rebuild"));
    }
    r
}

/// Swaps the icon source's vtable slot to our function when it holds the
/// stock one.
unsafe fn swap_slot(base: usize, from: usize, to: usize) -> bool {
    let slot = (base + ICON_SOURCE_SLOT as usize) as *mut usize;
    if slot.read_volatile() != from {
        return false;
    }
    let mut old = 0u32;
    if win::VirtualProtect(slot as *mut c_void, 8, 0x04, &mut old) == 0 {
        return false;
    }
    slot.write_volatile(to);
    let mut unused = 0u32;
    win::VirtualProtect(slot as *mut c_void, 8, old, &mut unused);
    true
}

/// Checks the icon functions and swaps the icon source slot.
pub fn install(base: usize, size: usize) -> Result<(), String> {
    if LIB.len() < 8 || !(LIB.starts_with(b"GFX") || LIB.starts_with(b"CFX") || LIB.starts_with(b"FWS")) {
        return Err(String::from("the keycap library is not a movie"));
    }
    let _ = size;
    BASE.store(base, Ordering::Release);
    if !unsafe { swap_slot(base, base + ICON_SOURCE as usize, icon_source as *const () as usize) } {
        return Err(String::from("the icon source slot does not hold the stock function"));
    }
    Ok(())
}
