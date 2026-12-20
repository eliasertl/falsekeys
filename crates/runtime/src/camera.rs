//! Mouse look for the game world and the cursor lock in gameplay.
//!
//! Ported from truekeys' `crates/controls/src/camera.rs` (the native mouse
//! look and raw mouse input) and `crates/controls/src/confine.rs` (the cursor
//! pinned to the window's centre and hidden in play, shown in menus)
//! (https://github.com/FiveNine/truekeys, GPL-3.0) by FiveNine; see NOTICE.
//!
//! **In.** A dedicated `HWND_MESSAGE` thread registers raw mouse input
//! (`RIDEV_INPUTSINK`) and drains `WM_INPUT` with `GetRawInputData` into an
//! atomic `(dx, dy)` pair. The game window's subclass is a fallback for
//! `WM_INPUT` that arrives there. Only relative movement counts.
//!
//! **Camera.** The game fills a camera's look input block with this frame's
//! heading / pitch deltas at `0x140E4E3D0` (`LOOK_PULL`), called from two
//! sites. Both calls are redirected through [`look_pull`], which calls the
//! stock function and then adds the mouse counts since the last block straight
//! into the block's deltas (`+0x00` heading, `+0x04` pitch), scaled by the
//! block's zoom factors. Two blocks in one frame (a camera blend) get the same
//! movement.
//!
//! **Cursor.** In gameplay the Windows cursor is hidden and pinned to the
//! centre of the game window (a 1x1 clip rectangle), so the mouse never
//! leaves the game. In menus and on the map the cursor is shown again and
//! kept inside the client area; the map then uses it as its pointer.

use core::ffi::c_void;
use core::sync::atomic::{
    AtomicBool, AtomicU32, AtomicU64, AtomicU8, AtomicUsize, Ordering,
};
use std::sync::Mutex;
use std::time::Instant;

use falsekeys_controls::settings::MouseSettings;

use crate::win::{self, Hwnd};

/// The game function that fills a camera's look block, and its two call
/// sites (truekeys camera.rs `LOOK_PULL` / `LOOK_PULL_CALLS`).
pub const LOOK_PULL: u32 = 0x00E4_E3D0;
pub const LOOK_PULL_CALLS: [u32; 2] = [0x0322_0CD3, 0x0420_A142];
/// The game's engine clock in ms, stamped into the look block.
const ENGINE_TIME_MS: usize = 0x0ABB_EF40;
/// Radians per mouse count at sensitivity 1 (truekeys stock value).
const RADIANS_PER_COUNT: f32 = 0.0007;

static BASE: AtomicUsize = AtomicUsize::new(0);
/// The mouse settings (`keybinds.json` `"mouse"`): scale at sensitivity 1, the
/// aiming factor, the vertical factor and the Y invert.
static LOOK_SCALE: AtomicU32 = AtomicU32::new(RADIANS_PER_COUNT.to_bits());
static AIM_FACTOR: AtomicU32 = AtomicU32::new(0.7f32.to_bits());
static VERTICAL_FACTOR: AtomicU32 = AtomicU32::new(1.0f32.to_bits());
static INVERT_Y: AtomicBool = AtomicBool::new(false);

/// Applies the mouse settings from `keybinds.json`; the next frame uses them.
pub fn set_mouse(mouse: &MouseSettings) {
    LOOK_SCALE.store((RADIANS_PER_COUNT * mouse.sensitivity).to_bits(), Ordering::Relaxed);
    AIM_FACTOR.store(mouse.aim_sensitivity.to_bits(), Ordering::Relaxed);
    VERTICAL_FACTOR.store(mouse.vertical_sensitivity.to_bits(), Ordering::Relaxed);
    INVERT_Y.store(mouse.invert_y, Ordering::Relaxed);
}

// --- Mouse counts --------------------------------------------------------------------------

/// Two `i32` mouse counters packed into one `AtomicU64`, so `(dx, dy)` are
/// always added and drained as one pair.
struct AtomicPair(AtomicU64);

impl AtomicPair {
    const fn new() -> Self {
        Self(AtomicU64::new(0))
    }

    #[inline]
    fn pack(dx: i32, dy: i32) -> u64 {
        u64::from(dx as u32) | (u64::from(dy as u32) << 32)
    }

    #[inline]
    fn unpack(bits: u64) -> (i32, i32) {
        (bits as u32 as i32, (bits >> 32) as u32 as i32)
    }

    fn add(&self, dx: i32, dy: i32) {
        if dx == 0 && dy == 0 {
            return;
        }
        let mut cur = self.0.load(Ordering::Relaxed);
        loop {
            let (cx, cy) = Self::unpack(cur);
            let next = Self::pack(cx.wrapping_add(dx), cy.wrapping_add(dy));
            match self.0.compare_exchange_weak(cur, next, Ordering::Release, Ordering::Relaxed) {
                Ok(_) => return,
                Err(actual) => cur = actual,
            }
        }
    }

    fn set(&self, dx: i32, dy: i32) {
        self.0.store(Self::pack(dx, dy), Ordering::Release);
    }

    fn peek(&self) -> (i32, i32) {
        Self::unpack(self.0.load(Ordering::Acquire))
    }

    fn take(&self) -> (i32, i32) {
        Self::unpack(self.0.swap(0, Ordering::AcqRel))
    }

    fn clear(&self) {
        self.0.store(0, Ordering::Relaxed);
    }
}

static RAW_DELTA: AtomicPair = AtomicPair::new();
static RAW_FOCUSED: AtomicBool = AtomicBool::new(false);
/// Raw-input thread state: 0 not started, 1 starting, 2 active, 3 failed.
static RAW_STATE: AtomicU8 = AtomicU8::new(0);

const RID_INPUT: u32 = 0x1000_0003;
const RIM_TYPEMOUSE: u32 = 0;
const MOUSE_MOVE_ABSOLUTE: u16 = 1;

/// Static NUL-terminated UTF-16 class name: "FalsekeysRawMouse".
const RAW_CLASS_NAME: [u16; 18] = [
    b'F' as u16, b'a' as u16, b'l' as u16, b's' as u16, b'e' as u16, b'k' as u16, b'e' as u16,
    b'y' as u16, b's' as u16, b'R' as u16, b'a' as u16, b'w' as u16, b'M' as u16, b'o' as u16,
    b'u' as u16, b's' as u16, b'e' as u16, 0,
];

/// Reads one `WM_INPUT` mouse event and adds its relative counts.
pub unsafe fn on_raw_input(lparam: isize) {
    let mut buf = [0u64; 8];
    let mut size = 64u32;
    let got = win::GetRawInputData(
        lparam as *mut c_void,
        RID_INPUT,
        buf.as_mut_ptr().cast(),
        &mut size,
        24,
    );
    if got == u32::MAX || got < 48 {
        return;
    }
    let b = buf.as_ptr().cast::<u8>();
    if b.cast::<u32>().read_unaligned() != RIM_TYPEMOUSE {
        return;
    }
    let flags = b.add(24).cast::<u16>().read_unaligned();
    if flags & MOUSE_MOVE_ABSOLUTE != 0 {
        return;
    }
    let (dx, dy) = (
        b.add(36).cast::<i32>().read_unaligned(),
        b.add(40).cast::<i32>().read_unaligned(),
    );
    RAW_DELTA.add(dx, dy);
}

unsafe extern "system" fn raw_wndproc(hwnd: Hwnd, msg: u32, wparam: usize, lparam: isize) -> isize {
    if msg == win::WM_INPUT {
        if RAW_FOCUSED.load(Ordering::Relaxed) {
            on_raw_input(lparam);
        }
        // Win32 requires DefWindowProcW on WM_INPUT so the input buffer is freed.
        return win::DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    win::DefWindowProcW(hwnd, msg, wparam, lparam)
}

unsafe extern "system" fn raw_input_thread_main(_param: *mut c_void) -> u32 {
    let instance = win::GetModuleHandleW(core::ptr::null()) as usize;
    let wc = win::WndClassExW {
        cb_size: core::mem::size_of::<win::WndClassExW>() as u32,
        style: 0,
        lpfn_wnd_proc: raw_wndproc,
        cb_cls_extra: 0,
        cb_wnd_extra: 0,
        h_instance: instance,
        h_icon: 0,
        h_cursor: 0,
        hbr_background: 0,
        lpsz_menu_name: core::ptr::null(),
        lpsz_class_name: RAW_CLASS_NAME.as_ptr(),
        h_icon_sm: 0,
    };
    if win::RegisterClassExW(&wc) == 0 && win::GetLastError() != 1410 {
        RAW_STATE.store(3, Ordering::Release);
        crate::log::line("camera: raw mouse listener class failed; mouse look may not work");
        return 1;
    }
    let hwnd = win::CreateWindowExW(
        0,
        RAW_CLASS_NAME.as_ptr(),
        core::ptr::null(),
        0,
        0,
        0,
        0,
        0,
        (-3isize) as Hwnd, // HWND_MESSAGE
        core::ptr::null_mut(),
        instance as *mut c_void,
        core::ptr::null_mut(),
    );
    if hwnd.is_null() {
        RAW_STATE.store(3, Ordering::Release);
        crate::log::line("camera: raw mouse window failed; mouse look may not work");
        return 2;
    }
    let rid = win::RawInputDevice {
        us_usage_page: 0x01,
        us_usage: 0x02,
        dw_flags: win::RIDEV_INPUTSINK,
        hwnd_target: hwnd,
    };
    let ok = win::RegisterRawInputDevices(
        &rid,
        1,
        core::mem::size_of::<win::RawInputDevice>() as u32,
    );
    if ok == 0 {
        RAW_STATE.store(3, Ordering::Release);
        crate::log::line("camera: raw mouse registration failed; mouse look may not work");
        return 3;
    }
    RAW_STATE.store(2, Ordering::Release);
    crate::log::line("camera: raw mouse input on");
    let mut msg = win::Msg {
        hwnd: core::ptr::null_mut(),
        message: 0,
        wparam: 0,
        lparam: 0,
        time: 0,
        pt_x: 0,
        pt_y: 0,
    };
    while win::GetMessageW(&mut msg, hwnd, 0, 0) > 0 {
        win::DispatchMessageW(&msg);
    }
    RAW_STATE.store(3, Ordering::Release);
    0
}

/// Starts the dedicated raw-input thread once.
pub fn start_raw_input() {
    if RAW_STATE
        .compare_exchange(0, 1, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        return;
    }
    let spawned = std::thread::Builder::new()
        .name("falsekeys-raw-mouse".to_string())
        .spawn(|| unsafe {
            raw_input_thread_main(core::ptr::null_mut());
        });
    if spawned.is_err() {
        RAW_STATE.store(3, Ordering::Release);
        crate::log::line("camera: raw mouse thread could not start; mouse look may not work");
    }
}

/// Drains the mouse counts gathered since the last call (the wheel pointer and
/// the lockpick minigames use them instead of the camera).
pub fn take_counts() -> (i32, i32) {
    RAW_DELTA.take()
}

pub fn set_focused(focused: bool) {
    let was = RAW_FOCUSED.swap(focused, Ordering::Relaxed);
    if was && !focused {
        RAW_DELTA.clear();
    }
}

// --- Native look ---------------------------------------------------------------------------

static NATIVE_ON: AtomicBool = AtomicBool::new(false);
static NATIVE_SCALE: AtomicU32 = AtomicU32::new(0);
static NATIVE_INVERT: AtomicBool = AtomicBool::new(false);
static LATCH_BLOCK: AtomicUsize = AtomicUsize::new(0);
static LATCH_US: AtomicU64 = AtomicU64::new(0);
static LATCH_ENGINE_MS: AtomicU32 = AtomicU32::new(0);
static LATCH_DELTA: AtomicPair = AtomicPair::new();

/// Microseconds on a monotonic clock.
fn now_us() -> u64 {
    static START: Mutex<Option<Instant>> = Mutex::new(None);
    let mut guard = match START.lock() {
        Ok(g) => g,
        Err(p) => p.into_inner(),
    };
    let start = guard.get_or_insert_with(Instant::now);
    start.elapsed().as_micros() as u64
}

/// Whether a second camera block in the same engine tick gets the same delta.
fn share_latched(last_block: usize, block: usize, dt_us: u64, last_ms: u32, engine_ms: u32) -> bool {
    if last_block == 0 || block == last_block {
        return false;
    }
    dt_us < 1_500 || (engine_ms != 0 && engine_ms == last_ms && dt_us < 50_000)
}

pub fn set_base(base: usize) {
    BASE.store(base, Ordering::Release);
}

/// Switches the native mouse look on or off; `aiming` scales the look down.
pub fn set_native(active: bool, aiming: bool) {
    if active {
        let base_scale = f32::from_bits(LOOK_SCALE.load(Ordering::Relaxed));
        let mult = if aiming { f32::from_bits(AIM_FACTOR.load(Ordering::Relaxed)) } else { 1.0 };
        NATIVE_SCALE.store((base_scale * mult).to_bits(), Ordering::Relaxed);
        NATIVE_INVERT.store(INVERT_Y.load(Ordering::Relaxed), Ordering::Relaxed);
        NATIVE_ON.store(true, Ordering::Release);
    } else {
        NATIVE_ON.store(false, Ordering::Release);
        let _ = RAW_DELTA.take();
    }
}

/// Entered from the game's calls to the look function: calls the stock
/// function, then adds the mouse movement into the camera's look block.
pub unsafe extern "system" fn look_pull(block: usize, flag: usize) -> u64 {
    let base = BASE.load(Ordering::Relaxed);
    if base == 0 {
        return 0;
    }
    let orig: unsafe extern "system" fn(usize, usize) -> u64 =
        core::mem::transmute(base + LOOK_PULL as usize);
    let r = orig(block, flag);
    if block < 0x10000 || block & 3 != 0 {
        return r;
    }
    if !NATIVE_ON.load(Ordering::Relaxed) {
        return r;
    }
    let now = now_us();
    let engine_ms = ((base + ENGINE_TIME_MS) as *const u32).read_volatile();
    let last_us = LATCH_US.load(Ordering::Relaxed);
    let last_block = LATCH_BLOCK.load(Ordering::Relaxed);
    let last_ms = LATCH_ENGINE_MS.load(Ordering::Relaxed);
    let dt = now.saturating_sub(last_us);
    let (dx, dy) = if share_latched(last_block, block, dt, last_ms, engine_ms) {
        LATCH_DELTA.peek()
    } else {
        // Counts gathered while no camera asked are dropped, not turned into a jump.
        let (dx, dy) = RAW_DELTA.take();
        let (dx, dy) = if dt > 250_000 { (0, 0) } else { (dx, dy) };
        LATCH_BLOCK.store(block, Ordering::Relaxed);
        LATCH_US.store(now, Ordering::Relaxed);
        LATCH_ENGINE_MS.store(engine_ms, Ordering::Relaxed);
        LATCH_DELTA.set(dx, dy);
        (dx, dy)
    };
    if dx == 0 && dy == 0 {
        return r;
    }
    let scale = f32::from_bits(NATIVE_SCALE.load(Ordering::Relaxed));
    let b = block as *mut u8;
    let zoom = |o: usize| {
        let z = b.add(o).cast::<f32>().read_unaligned();
        if z.is_finite() && (0.02..=2.0).contains(&z) { z } else { 1.0 }
    };
    let ydir = if NATIVE_INVERT.load(Ordering::Relaxed) { 1.0 } else { -1.0 };
    let vertical = f32::from_bits(VERTICAL_FACTOR.load(Ordering::Relaxed));
    let dh = -(dx as f32) * scale * zoom(0x30);
    let dp = ydir * dy as f32 * scale * vertical * zoom(0x34);
    for (o, d) in [(0usize, dh), (4, dp)] {
        let p = b.add(o).cast::<f32>();
        let cur = p.read_unaligned();
        p.write_unaligned(if cur.is_finite() { cur + d } else { d });
    }
    // Mark the block as having look input this frame (truekeys layout).
    b.add(0x8C).cast::<f32>().write_unaligned(1.0);
    b.add(0x90).cast::<u32>().write_unaligned(engine_ms);
    b.add(0x94).write(1);
    r
}

// --- Cursor lock ---------------------------------------------------------------------------

/// The client area of `hwnd` on the screen: [left, top, right, bottom].
fn client_on_screen(hwnd: Hwnd) -> Option<[i32; 4]> {
    unsafe {
        let mut rect = win::Rect { left: 0, top: 0, right: 0, bottom: 0 };
        let mut origin = win::Point { x: 0, y: 0 };
        if win::GetClientRect(hwnd, &mut rect) == 0
            || win::ClientToScreen(hwnd, &mut origin) == 0
            || rect.right <= rect.left
            || rect.bottom <= rect.top
        {
            return None;
        }
        Some([
            origin.x,
            origin.y,
            origin.x + rect.right,
            origin.y + rect.bottom,
        ])
    }
}

fn clip_now() -> Option<[i32; 4]> {
    unsafe {
        let mut rect = win::Rect { left: 0, top: 0, right: 0, bottom: 0 };
        (win::GetClipCursor(&mut rect) != 0).then_some([rect.left, rect.top, rect.right, rect.bottom])
    }
}

fn set_clip(rect: Option<[i32; 4]>) {
    unsafe {
        match rect {
            Some([left, top, right, bottom]) => {
                let r = win::Rect { left, top, right, bottom };
                win::ClipCursor(&r);
            }
            None => {
                win::ClipCursor(core::ptr::null());
            }
        }
    }
}

fn cursor_none() {
    unsafe {
        win::SetCursor(core::ptr::null_mut());
    }
}

fn cursor_arrow() {
    unsafe {
        let arrow = win::LoadCursorW(core::ptr::null_mut(), 32512usize as *const u16);
        if !arrow.is_null() {
            win::SetCursor(arrow);
        }
    }
}

#[derive(Default)]
struct CursorState {
    /// Whether `ShowCursor(FALSE)` was applied for gameplay (and how many).
    hidden: bool,
    hides: i32,
    /// The clip rectangle we set last.
    clip: Option<[i32; 4]>,
}

static CURSOR: Mutex<Option<CursorState>> = Mutex::new(None);
static PLAY: AtomicBool = AtomicBool::new(false);
static LAST_SYNC_MS: AtomicU64 = AtomicU64::new(0);

/// Posted from the per-frame step so the cursor work runs on the window's thread.
const WM_APP_SYNC_CURSOR: u32 = win::WM_APP + 0x174B;

fn with_cursor<T>(f: impl FnOnce(&mut CursorState) -> T) -> T {
    let mut guard = match CURSOR.lock() {
        Ok(g) => g,
        Err(p) => p.into_inner(),
    };
    f(guard.get_or_insert_with(CursorState::default))
}

fn hide_cursor_on_window_thread() {
    cursor_none();
    unsafe {
        let mut n = 0;
        while n < 64 {
            n += 1;
            if win::ShowCursor(0) < 0 {
                break;
            }
        }
        with_cursor(|s| {
            s.hidden = true;
            s.hides = n;
        });
    }
}

fn show_cursor_on_window_thread() {
    let hides = with_cursor(|s| {
        let hides = if s.hidden { s.hides } else { 0 };
        s.hidden = false;
        s.hides = 0;
        hides
    });
    unsafe {
        for _ in 0..hides {
            win::ShowCursor(1);
        }
    }
    cursor_arrow();
}

/// Releases the cursor: shown again and clip removed when it was ours.
fn let_go() {
    RAW_FOCUSED.store(false, Ordering::Relaxed);
    RAW_DELTA.clear();
    show_cursor_on_window_thread();
    let clip = clip_now();
    let ours = with_cursor(|s| {
        let ours = s.clip.take().is_some_and(|c| Some(c) == clip);
        ours
    });
    if ours {
        set_clip(None);
    }
}

/// Applies the cursor state on the window's thread (truekeys confine.rs).
fn check_cursor(hwnd: Hwnd) {
    if !RAW_FOCUSED.load(Ordering::Relaxed) || unsafe { win::GetForegroundWindow() } != hwnd {
        return;
    }
    let Some([left, top, right, bottom]) = client_on_screen(hwnd) else {
        return;
    };
    if PLAY.load(Ordering::Relaxed) {
        let hidden = with_cursor(|s| s.hidden);
        if !hidden {
            hide_cursor_on_window_thread();
        }
        // Pin the cursor to the centre of the game window.
        let (x, y) = ((left + right) / 2, (top + bottom) / 2);
        let pin = [x, y, x + 1, y + 1];
        if clip_now() != Some(pin) {
            let ours = with_cursor(|s| s.clip.is_some());
            if !ours || clip_now() == with_cursor(|s| s.clip) {
                unsafe {
                    win::SetCursorPos(x, y);
                }
                set_clip(Some(pin));
                with_cursor(|s| s.clip = Some(pin));
            }
        }
    } else {
        show_cursor_on_window_thread();
        let client = [left, top, right, bottom];
        if clip_now() != Some(client) {
            set_clip(Some(client));
            with_cursor(|s| s.clip = Some(client));
        }
    }
}

/// Window messages the cursor lock and raw input handle before the game.
/// Returns true when the message is fully handled.
pub unsafe fn wndproc_before(hwnd: Hwnd, msg: u32, wparam: usize, lparam: isize) -> bool {
    match msg {
        win::WM_INPUT => {
            if RAW_FOCUSED.load(Ordering::Relaxed) {
                on_raw_input(lparam);
            }
            false
        }
        win::WM_SETCURSOR => {
            if lparam & 0xFFFF == 1 {
                // HTCLIENT: no cursor over the picture in play, arrow in menus.
                if PLAY.load(Ordering::Relaxed) {
                    cursor_none();
                } else {
                    cursor_arrow();
                }
                true
            } else {
                false
            }
        }
        win::WM_ACTIVATE => {
            if wparam & 0xFFFF == 0 {
                let_go();
            } else {
                set_focused(true);
            }
            false
        }
        win::WM_SETFOCUS => {
            set_focused(true);
            false
        }
        win::WM_KILLFOCUS => {
            let_go();
            false
        }
        WM_APP_SYNC_CURSOR => {
            check_cursor(hwnd);
            true
        }
        _ => false,
    }
}

/// Called every game frame: `play` is gameplay (lock the cursor), false in
/// menus and on the map (free cursor inside the window).
pub fn sync_cursor(focus: Option<Hwnd>, play: bool, now: u64) {
    set_focused(focus.is_some());
    let prev = PLAY.swap(play, Ordering::Relaxed);
    let Some(hwnd) = focus else {
        return;
    };
    let due = now.saturating_sub(LAST_SYNC_MS.load(Ordering::Relaxed)) >= 250;
    if prev != play || due {
        LAST_SYNC_MS.store(now, Ordering::Relaxed);
        unsafe {
            win::PostMessageW(hwnd, WM_APP_SYNC_CURSOR, 0, 0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atomic_pair_accumulates_and_drains_signed_deltas() {
        let pair = AtomicPair::new();
        pair.add(-1, 5);
        pair.add(-2, -10);
        pair.add(100, 3);
        assert_eq!(pair.peek(), (97, -2));
        assert_eq!(pair.take(), (97, -2));
        assert_eq!(pair.take(), (0, 0));
        pair.set(-42, 17);
        assert_eq!(pair.peek(), (-42, 17));
        pair.clear();
        assert_eq!(pair.peek(), (0, 0));
    }

    #[test]
    fn share_latched_reuses_delta_for_a_blend_camera() {
        assert!(!share_latched(0, 0x1000, 100, 500, 500));
        assert!(!share_latched(0x1000, 0x1000, 100, 500, 500));
        assert!(share_latched(0x1000, 0x2000, 1_499, 0, 0));
        assert!(!share_latched(0x1000, 0x2000, 1_500, 0, 0));
        assert!(share_latched(0x1000, 0x2000, 12_000, 1000, 1000));
        assert!(!share_latched(0x1000, 0x2000, 50_000, 1000, 1000));
        assert!(!share_latched(0x1000, 0x2000, 12_000, 1000, 1016));
    }
}
