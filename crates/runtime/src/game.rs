//! Finds the mapped game image and its name hash.
//!
//! The supported build is the console GTA VI 1.0.2.1 image (`game_scarlett_master.exe`):
//! its PE header link time stamp and image size identify it (the same check
//! truekeys' stand-in uses in `crates/runtime/src/standin.rs`). VODKA maps the
//! game image into its own process, so the base is found by looking for that
//! header (at the preferred base first, then by walking the committed regions
//! with `VirtualQuery`).

use core::ffi::c_void;
use core::sync::atomic::{AtomicUsize, Ordering};

use crate::hooks;
use crate::win;

/// The game's action hash table (action index 0x33 = `INPUT_ATTACK`).
const ACTION_HASH_TABLE: usize = 0x0619_1240;

/// The supported build: PE link time stamp and SizeOfImage.
const BUILD_TIME_STAMP: u32 = 0x6AF7_83D4;
const BUILD_IMAGE_SIZE: u32 = 0x0B06_D000;
/// The usual preferred base of the game image (PE ImageBase 0x140000000).
const PREFERRED_BASE: usize = 0x1_4000_0000;

static BASE: AtomicUsize = AtomicUsize::new(0);

/// The game image base, or 0 before it was found.
pub fn base() -> usize {
    BASE.load(Ordering::Acquire)
}

/// The game's name hash: Bob Jenkins' one-at-a-time hash over the lower-case
/// bytes (ported from truekeys' `crates/host/src/hash.rs`, GPL-3.0).
pub fn joaat(s: &str) -> u32 {
    let mut h: u32 = 0;
    for &b in s.as_bytes() {
        h = h.wrapping_add(u32::from(b.to_ascii_lowercase()));
        h = h.wrapping_add(h << 10);
        h ^= h >> 6;
    }
    h = h.wrapping_add(h << 3);
    h ^= h >> 11;
    h.wrapping_add(h << 15)
}

/// Fault-free read of `N` bytes at `at` through `ReadProcessMemory` on this
/// process: a bad pointer returns None instead of faulting. This is the read
/// for per-frame code (the phone check costs 25-36 us per frame with it).
pub fn read_bytes<const N: usize>(at: usize) -> Option<[u8; N]> {
    if at < 0x1_0000 {
        return None;
    }
    let mut b = [0u8; N];
    let ok = unsafe {
        win::ReadProcessMemory(
            win::GetCurrentProcess(),
            at as *const c_void,
            b.as_mut_ptr().cast(),
            N,
            core::ptr::null_mut(),
        ) != 0
    };
    ok.then_some(b)
}

/// Whether the whole range is committed readable memory. The game image can
/// be mapped, moved or unmapped while VODKA starts, so every read of a base
/// found earlier is checked with this first.
///
/// Not for per-frame code: every call is a `VirtualQuery`, and a per-frame
/// check built on it took 64 ms per frame in the world (see MEMORY.md). Use
/// [`read_bytes`] there.
pub fn readable(addr: usize, len: usize) -> bool {
    if addr < 0x10000 || len == 0 || addr.checked_add(len).is_none() {
        return false;
    }
    let mut at = addr;
    let end = addr + len;
    while at < end {
        let mut info = unsafe { core::mem::zeroed::<win::MemoryBasicInformation>() };
        let got = unsafe {
            win::VirtualQuery(at as *const c_void, &mut info, core::mem::size_of::<win::MemoryBasicInformation>())
        };
        if got == 0 || info.state != win::MEM_COMMIT || info.protect & (win::PAGE_NOACCESS | win::PAGE_GUARD) != 0 {
            return false;
        }
        match at.checked_add(info.region_size.max(0x1000)) {
            Some(next) if next > at => at = next,
            _ => return false,
        }
    }
    true
}

/// The NT header of the image at `base`, when its header is readable.
unsafe fn nt_header(base: usize) -> Option<usize> {
    if base < 0x10000 || base % 0x1000 != 0 || !readable(base, 0x40) {
        return None;
    }
    if (base as *const u16).read_unaligned() != 0x5A4D {
        return None;
    }
    let e_lfanew = ((base + 0x3C) as *const u32).read_unaligned() as usize;
    let nt = base.checked_add(e_lfanew)?;
    readable(nt, 0x58).then_some(nt)
}

/// Whether the mapped image at `base` is the supported build.
unsafe fn supported(base: usize) -> bool {
    let Some(nt) = nt_header(base) else {
        return false;
    };
    let stamp = ((nt + 8) as *const u32).read_unaligned();
    let size = ((nt + 0x18 + 56) as *const u32).read_unaligned();
    stamp == BUILD_TIME_STAMP && size == BUILD_IMAGE_SIZE
}

/// Whether `base` holds the supported build with its action table readable.
/// VODKA maps the game image in steps while it starts, so a base that has
/// the right header can still be a temporary mapping without the data.
unsafe fn verified(base: usize) -> bool {
    if !supported(base) {
        return false;
    }
    let table = base + ACTION_HASH_TABLE;
    if !readable(table, hooks::ACTIONS * 4) {
        return false;
    }
    ((table as *const u32).add(0x33).read_unaligned()) == joaat("INPUT_ATTACK")
}

/// Looks for the mapped supported game image and remembers its base.
pub fn find_and_store() -> usize {
    let existing = base();
    if existing != 0 {
        if unsafe { verified(existing) } {
            return existing;
        }
        // The image was unmapped or moved (VODKA remaps it while it starts).
        BASE.store(0, Ordering::Release);
    }
    let mut found = 0usize;
    unsafe {
        if verified(PREFERRED_BASE) {
            found = PREFERRED_BASE;
        }
        if found == 0 {
            // Walk the address space in VirtualQuery-sized steps.
            let mut at: usize = 0x0001_0000;
            while at < 0x7FFF_FFFF_0000 {
                let mut info = core::mem::zeroed::<win::MemoryBasicInformation>();
                let len = win::VirtualQuery(at as *const c_void, &mut info, core::mem::size_of::<win::MemoryBasicInformation>());
                if len == 0 {
                    break;
                }
                let size = info.region_size.max(0x1000);
                // The module header page is PAGE_READONLY (0x02), so any
                // committed readable page type counts here; supported()
                // checks the header itself.
                if info.state == win::MEM_COMMIT
                    && info.protect & (win::PAGE_NOACCESS | win::PAGE_GUARD) == 0
                    && verified(at)
                {
                    found = at;
                    break;
                }
                match at.checked_add(size) {
                    Some(next) if next > at => at = next,
                    _ => break,
                }
            }
        }
    }
    if found != 0 {
        BASE.store(found, Ordering::Release);
    }
    found
}

/// The image's mapped size from its PE header (0 when its header is not
/// readable, for example after the image was unmapped or moved).
pub fn image_size(base: usize) -> usize {
    if base == 0 || !readable(base, 0x40) {
        return 0;
    }
    unsafe {
        let Some(nt) = nt_header(base) else {
            return 0;
        };
        ((nt + 0x18 + 56) as *const u32).read_unaligned() as usize
    }
}

#[cfg(test)]
mod tests {
    use super::joaat;

    #[test]
    fn joaat_matches_the_game_hashes() {
        assert_eq!(joaat("INPUT_ATTACK"), 0x07CE_1E61);
        assert_eq!(joaat("input_attack"), 0x07CE_1E61);
    }
}
