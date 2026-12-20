//! The Windows functions the input code calls, imported directly (this crate
//! already uses std and links kernel32/user32).
//!
//! falsekeys is a normal DLL loaded by VODKA into the game process. These
//! declarations keep the raw calls in one place.

#![allow(dead_code)]

use core::ffi::c_void;

pub type Hwnd = *mut c_void;

pub const GWLP_WNDPROC: i32 = -4;
pub const WM_MOUSEWHEEL: u32 = 0x020A;
pub const WM_INPUT: u32 = 0x00FF;
pub const WM_SETCURSOR: u32 = 0x0020;
pub const WM_ACTIVATE: u32 = 0x0006;
pub const WM_SETFOCUS: u32 = 0x0007;
pub const WM_KILLFOCUS: u32 = 0x0008;
pub const WM_APP: u32 = 0x8000;
pub const RIDEV_INPUTSINK: u32 = 0x0000_0100;
pub const PAGE_EXECUTE_READWRITE: u32 = 0x40;
pub const PAGE_NOACCESS: u32 = 0x01;
pub const PAGE_GUARD: u32 = 0x100;
pub const MEM_COMMIT: u32 = 0x1000;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryBasicInformation {
    pub base_address: *mut c_void,
    pub allocation_base: *mut c_void,
    pub allocation_protect: u32,
    pub partition_id: u16,
    pub region_size: usize,
    pub state: u32,
    pub protect: u32,
    pub mem_type: u32,
}

pub type WndProc = unsafe extern "system" fn(Hwnd, u32, usize, isize) -> isize;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

#[repr(C)]
pub struct WndClassExW {
    pub cb_size: u32,
    pub style: u32,
    pub lpfn_wnd_proc: unsafe extern "system" fn(Hwnd, u32, usize, isize) -> isize,
    pub cb_cls_extra: i32,
    pub cb_wnd_extra: i32,
    pub h_instance: usize,
    pub h_icon: usize,
    pub h_cursor: usize,
    pub hbr_background: usize,
    pub lpsz_menu_name: *const u16,
    pub lpsz_class_name: *const u16,
    pub h_icon_sm: usize,
}

#[repr(C)]
pub struct RawInputDevice {
    pub us_usage_page: u16,
    pub us_usage: u16,
    pub dw_flags: u32,
    pub hwnd_target: Hwnd,
}

#[repr(C)]
pub struct Msg {
    pub hwnd: Hwnd,
    pub message: u32,
    pub wparam: usize,
    pub lparam: isize,
    pub time: u32,
    pub pt_x: i32,
    pub pt_y: i32,
}

const _: () = assert!(core::mem::size_of::<WndClassExW>() == 80);
const _: () = assert!(core::mem::size_of::<RawInputDevice>() == 16);
const _: () = assert!(core::mem::size_of::<Msg>() == 48);

#[link(name = "kernel32")]
extern "system" {
    pub fn GetCurrentProcess() -> *mut c_void;
    pub fn GetCurrentProcessId() -> u32;
    pub fn VirtualProtect(address: *mut c_void, size: usize, new_protect: u32, old_protect: *mut u32) -> i32;
    pub fn VirtualQuery(address: *const c_void, info: *mut MemoryBasicInformation, length: usize) -> usize;
    pub fn ReadProcessMemory(
        process: *mut c_void,
        base: *const c_void,
        buffer: *mut c_void,
        size: usize,
        read: *mut usize,
    ) -> i32;
    pub fn FlushInstructionCache(process: *mut c_void, base: *const c_void, size: usize) -> i32;
    pub fn GetModuleHandleW(name: *const u16) -> *mut c_void;
    pub fn GetTickCount64() -> u64;
    pub fn GetLastError() -> u32;
}

#[link(name = "user32")]
extern "system" {
    pub fn GetAsyncKeyState(vk: i32) -> i16;
    pub fn GetForegroundWindow() -> Hwnd;
    pub fn GetWindowThreadProcessId(hwnd: Hwnd, process_id: *mut u32) -> u32;
    pub fn GetWindowLongPtrW(hwnd: Hwnd, index: i32) -> isize;
    pub fn SetWindowLongPtrW(hwnd: Hwnd, index: i32, value: isize) -> isize;
    pub fn CallWindowProcW(prev: isize, hwnd: Hwnd, msg: u32, wparam: usize, lparam: isize) -> isize;
    pub fn GetClientRect(hwnd: Hwnd, rect: *mut Rect) -> i32;
    pub fn ClientToScreen(hwnd: Hwnd, point: *mut Point) -> i32;
    pub fn GetCursorPos(point: *mut Point) -> i32;
    pub fn RegisterClassExW(wc: *const WndClassExW) -> u16;
    pub fn CreateWindowExW(
        ex_style: u32,
        class_name: *const u16,
        window_name: *const u16,
        style: u32,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        parent: Hwnd,
        menu: *mut c_void,
        instance: *mut c_void,
        param: *mut c_void,
    ) -> Hwnd;
    pub fn DefWindowProcW(hwnd: Hwnd, msg: u32, wparam: usize, lparam: isize) -> isize;
    pub fn GetMessageW(msg: *mut Msg, hwnd: Hwnd, min: u32, max: u32) -> i32;
    pub fn DispatchMessageW(msg: *const Msg) -> isize;
    pub fn PostMessageW(hwnd: Hwnd, msg: u32, wparam: usize, lparam: isize) -> i32;
    pub fn RegisterRawInputDevices(devices: *const RawInputDevice, count: u32, size: u32) -> i32;
    pub fn GetRawInputData(
        raw_input: *mut c_void,
        command: u32,
        data: *mut c_void,
        size: *mut u32,
        header_size: u32,
    ) -> u32;
    pub fn ClipCursor(rect: *const Rect) -> i32;
    pub fn GetClipCursor(rect: *mut Rect) -> i32;
    pub fn SetCursorPos(x: i32, y: i32) -> i32;
    pub fn ShowCursor(show: i32) -> i32;
    pub fn SetCursor(cursor: *mut c_void) -> *mut c_void;
    pub fn LoadCursorW(instance: *mut c_void, name: *const u16) -> *mut c_void;
}

/// Milliseconds since the system started.
pub fn now_ms() -> u64 {
    unsafe { GetTickCount64() }
}

/// `GetAsyncKeyState(vk) < 0`.
pub fn async_key_down(vk: u16) -> bool {
    unsafe { GetAsyncKeyState(i32::from(vk)) < 0 }
}

/// Writes `bytes` at `at` after making the page writable, flushes the
/// instruction cache and restores the old protection.
pub unsafe fn write_memory(at: usize, bytes: &[u8]) -> bool {
    let mut old = 0u32;
    if VirtualProtect(at as *mut c_void, bytes.len(), PAGE_EXECUTE_READWRITE, &mut old) == 0 {
        return false;
    }
    core::ptr::copy_nonoverlapping(bytes.as_ptr(), at as *mut u8, bytes.len());
    let mut unused = 0u32;
    VirtualProtect(at as *mut c_void, bytes.len(), old, &mut unused);
    FlushInstructionCache(GetCurrentProcess(), at as *const c_void, bytes.len());
    true
}
