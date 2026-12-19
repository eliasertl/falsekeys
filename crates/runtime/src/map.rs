//! Mouse-wheel zoom on the world map, from truekeys' worldmap.rs (GPL-3.0,
//! FiveNine): the map update asks its widget holder for the map camera; that
//! call is redirected, and the wheel notches queued by the input step are
//! applied to the camera through the map's own zoom function, eased in over a
//! few frames about the screen's centre. No pad input.
//!
//! The camera fields used (build 1.0.2.1, as truekeys): +0x1C0 the viewport
//! (null: not drawn), +0x314 the zoom, +0x350 / +0x478 an eased move toward a
//! target, +0x3CC an interior's view, +0x450 still opening, +0x48B the
//! cursor's snapping (2: free).

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering};

use crate::game;
use crate::win;

/// The call in the map update to the camera getter, and the getter itself
/// (truekeys worldmap.rs `CAMERA_CALL` / `CAMERA_GET`).
pub const CAMERA_CALL: u32 = 0x0232_2EC3;
pub const CAMERA_GET: u32 = 0x0232_4020;
const ZOOM_ABOUT: usize = 0x022D_AF20;
const AFTER_MOVE: usize = 0x022C_9BE0;
const MARK_MOVED: usize = 0x0232_4120;
const IDLE_RESET: usize = 0x022D_DFC0;
const MANAGER: usize = 0x074F_C260;

/// The first bytes of the functions called, as the supported build has them:
/// checked before the map is touched, so another build leaves it alone.
const PROLOGUES: [(usize, &[u8]); 4] = [
    (
        ZOOM_ABOUT,
        &[0x48, 0x83, 0xEC, 0x28, 0x48, 0x83, 0xB9, 0xC0, 0x01, 0x00, 0x00, 0x00],
    ),
    (AFTER_MOVE, &[0x56, 0x48, 0x83, 0xEC, 0x40]),
    (MARK_MOVED, &[0x38, 0x91, 0x5B, 0x01, 0x00, 0x00]),
    (
        IDLE_RESET,
        &[0xC7, 0x81, 0xB8, 0x04, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xC3],
    ),
];

/// Each wheel notch zooms by 1.25: its natural log (the factor of a part of a
/// notch is e^(part * it)).
const NOTCH_LN: f32 = 0.223_143_55;
/// The zoom still to come eases in with this time constant (ms): about 95% of
/// a notch within 3x.
const ZOOM_EASE_MS: f32 = 60.0;

static BASE: AtomicUsize = AtomicUsize::new(0);
/// Whether the map functions match the supported build.
static MAP_OK: AtomicBool = AtomicBool::new(false);
/// The input handler at the last camera fetch (the map update's rsi).
static HANDLER: AtomicUsize = AtomicUsize::new(0);
/// When the map's camera was last fetched for an open, drawn map (ms; 0 never).
static SEEN_MS: AtomicU64 = AtomicU64::new(0);
/// Wheel notches still to zoom (+ in, - out; f32 bits): the map update eases
/// them in over a few frames rather than one jump per notch.
static ZOOM_PENDING: AtomicU32 = AtomicU32::new(0);
/// When the map update last eased the zoom (ms; 0: not yet).
static ZOOM_AT: AtomicU64 = AtomicU64::new(0);

/// Checks the map functions and stores the base. Returns whether they match.
pub fn set_base(base: usize, size: usize) -> bool {
    let ok = PROLOGUES.iter().all(|&(rva, bytes)| {
        rva + bytes.len() <= size
            && game::readable(base + rva, bytes.len())
            && unsafe { core::slice::from_raw_parts((base + rva) as *const u8, bytes.len()) } == bytes
    });
    BASE.store(base, Ordering::Release);
    MAP_OK.store(ok, Ordering::Release);
    ok
}

/// Whether the map was open and drawn within the last `within_ms`.
pub fn open(now_ms: u64, within_ms: u64) -> bool {
    let seen = SEEN_MS.load(Ordering::Relaxed);
    seen != 0 && now_ms.saturating_sub(seen) <= within_ms
}

/// Queues `notches` wheel notches (+ in; a fraction for a high-resolution
/// wheel), eased in by the next map updates.
pub fn zoom(notches: f32) {
    if !notches.is_finite() || notches == 0.0 {
        return;
    }
    let _ = ZOOM_PENDING.fetch_update(Ordering::AcqRel, Ordering::Acquire, |bits| {
        Some((f32::from_bits(bits) + notches).clamp(-12.0, 12.0).to_bits())
    });
}

/// Drops what is queued (the map closed).
pub fn clear() {
    ZOOM_PENDING.store(0, Ordering::Relaxed);
    ZOOM_AT.store(0, Ordering::Relaxed);
}

/// The part of `pending` notches to zoom now, `dt_ms` after the last step: an
/// ease-out with [`ZOOM_EASE_MS`]; a remainder under a hundredth of a notch
/// goes at once.
pub fn zoom_step(pending: f32, dt_ms: u64) -> f32 {
    if !pending.is_finite() {
        return 0.0;
    }
    if pending.abs() < 0.01 {
        return pending;
    }
    pending * (dt_ms as f32 / ZOOM_EASE_MS).clamp(0.0, 1.0)
}

/// e^x without libm for the zoom factor (|x| up to a few): halved until small,
/// a short series, then squared back.
pub fn exp(x: f32) -> f32 {
    if !x.is_finite() {
        return 1.0;
    }
    let (mut y, mut halvings) = (x, 0);
    while y.abs() > 0.125 && halvings < 16 {
        y *= 0.5;
        halvings += 1;
    }
    let mut e = 1.0 + y * (1.0 + y / 2.0 * (1.0 + y / 3.0 * (1.0 + y / 4.0 * (1.0 + y / 5.0))));
    for _ in 0..halvings {
        e *= e;
    }
    e
}

#[repr(C, align(16))]
struct Vec4([f32; 4]);

/// Entered from the map update's `call` to the camera getter: notes the
/// handler (rsi), then on to [`camera_fetched`] with the getter's argument.
#[unsafe(naked)]
pub(crate) unsafe extern "system" fn camera_stub(_holder: usize) -> usize {
    core::arch::naked_asm!(
        "mov [rip + {h}], rsi",
        "jmp {f}",
        h = sym HANDLER,
        f = sym camera_fetched,
    );
}

/// Gets the map camera from the game and applies the queued zoom to it.
unsafe extern "system" fn camera_fetched(holder: usize) -> usize {
    let base = BASE.load(Ordering::Acquire);
    if base == 0 {
        return 0;
    }
    let get: unsafe extern "system" fn(usize) -> usize =
        core::mem::transmute(base + CAMERA_GET as usize);
    let camera = get(holder);
    if camera < 0x10000 || camera & 0xF != 0 {
        return camera;
    }
    let viewport = ((camera + 0x1C0) as *const usize).read_unaligned();
    let opening = ((camera + 0x450) as *const u32).read_unaligned() != 0;
    if viewport == 0 {
        return camera;
    }
    SEEN_MS.store(win::now_ms().max(1), Ordering::Relaxed);
    if opening || !MAP_OK.load(Ordering::Acquire) {
        return camera;
    }
    let now = win::now_ms();
    let last = ZOOM_AT.swap(now, Ordering::AcqRel);
    let dt = if last == 0 { 16 } else { now.saturating_sub(last).min(100) };
    let mut step = 0.0f32;
    let _ = ZOOM_PENDING.fetch_update(Ordering::AcqRel, Ordering::Acquire, |bits| {
        let pending = f32::from_bits(bits);
        step = zoom_step(pending, dt);
        Some((pending - step).to_bits())
    });
    let interior = ((camera + 0x3CC) as *const u8).read() != 0;
    if interior {
        // The interior's view has its own zoom: nothing queued carries over.
        ZOOM_PENDING.store(0, Ordering::Relaxed);
    } else if step != 0.0 {
        stop_easing(camera);
        let factor = exp(step * NOTCH_LN);
        let about = Vec4([0.5, 0.5, 0.0, 0.0]);
        let zoom_about: unsafe extern "system" fn(usize, f32, *const Vec4) -> u8 =
            core::mem::transmute(base + ZOOM_ABOUT);
        zoom_about(camera, factor, &about);
        ((camera + 0x48B) as *mut u8).write(2);
        let after: unsafe extern "system" fn(usize) = core::mem::transmute(base + AFTER_MOVE);
        after(camera);
        let manager = ((base + MANAGER) as *const usize).read_unaligned();
        if manager > 0x10000 && manager & 7 == 0 {
            let reset: unsafe extern "system" fn(usize) = core::mem::transmute(base + IDLE_RESET);
            reset(manager);
        }
        let handler = HANDLER.load(Ordering::Relaxed);
        if handler > 0x10000 && handler & 7 == 0 {
            let mark: unsafe extern "system" fn(usize, u8) =
                core::mem::transmute(base + MARK_MOVED);
            mark(handler, 1);
        }
    }
    camera
}

/// Ends an eased move the map is making toward a target, so the player's zoom
/// isn't undone.
unsafe fn stop_easing(camera: usize) {
    if ((camera + 0x350) as *const u32).read_unaligned() != 0 {
        ((camera + 0x350) as *mut u32).write_unaligned(0);
        ((camera + 0x478) as *mut u32).write_unaligned(0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map_zoom_eases_a_notch_in_over_a_few_frames() {
        let mut pending = 1.0f32;
        let mut done = 0.0f32;
        for _ in 0..3 {
            let step = zoom_step(pending, 16);
            assert!(step > 0.0 && step < pending, "a frame zooms part of the notch: {step}");
            pending -= step;
            done += step;
        }
        for _ in 0..30 {
            let step = zoom_step(pending, 16);
            pending -= step;
            done += step;
        }
        assert!((done - 1.0).abs() < 1e-3 && pending.abs() < 1e-3, "the whole notch zooms: {done}");
        assert_eq!(zoom_step(-0.005, 16), -0.005, "a crumb goes at once");
        assert_eq!(zoom_step(2.0, 500), 2.0, "after a long gap all of it goes");
        assert_eq!(zoom_step(f32::NAN, 16), 0.0);
    }

    #[test]
    fn exp_matches_std_for_zoom_factors() {
        for i in -60..=60 {
            let x = i as f32 * 0.05;
            assert!((exp(x) - x.exp()).abs() / x.exp() < 1e-5, "{x}");
        }
        assert!((exp(NOTCH_LN) - 1.25).abs() < 1e-5, "a notch zooms by 1.25");
    }
}
