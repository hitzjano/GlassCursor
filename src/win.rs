//! The few Windows functions this program needs, declared by hand to stay free of dependencies.
#![allow(non_snake_case, clippy::upper_case_acronyms)]

use std::ffi::c_void;

pub type Handle = *mut c_void;

#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq)]
pub struct POINT {
    pub x: i32,
    pub y: i32,
}

#[repr(C)]
pub struct CURSORINFO {
    pub size: u32,
    pub flags: u32,
    pub cursor: Handle,
    pub position: POINT,
}

#[repr(C)]
pub struct ICONINFO {
    pub is_icon: i32,
    pub x_hotspot: u32,
    pub y_hotspot: u32,
    pub mask: Handle,
    pub colour: Handle,
}

#[repr(C)]
#[derive(Default)]
pub struct BITMAPINFOHEADER {
    pub size: u32,
    pub width: i32,
    pub height: i32,
    pub planes: u16,
    pub bit_count: u16,
    pub compression: u32,
    pub image_size: u32,
    pub x_per_meter: i32,
    pub y_per_meter: i32,
    pub used: u32,
    pub important: u32,
    pub palette: u32,
}

#[repr(C)]
pub struct RAWINPUTDEVICE {
    pub page: u16,
    pub usage: u16,
    pub flags: u32,
    pub target: Handle,
}

#[repr(C)]
pub struct MSG {
    pub window: Handle,
    pub message: u32,
    pub wparam: usize,
    pub lparam: isize,
    pub time: u32,
    pub point: POINT,
    pub private: u32,
}

#[link(name = "user32")]
extern "system" {
    pub fn CreateIconIndirect(info: *const ICONINFO) -> Handle;
    pub fn CreateWindowExW(
        ex_style: u32,
        class: *const u16,
        title: *const u16,
        style: u32,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        parent: isize,
        menu: Handle,
        instance: Handle,
        data: Handle,
    ) -> Handle;
    pub fn DispatchMessageW(message: *const MSG) -> isize;
    pub fn GetCursorInfo(info: *mut CURSORINFO) -> i32;
    pub fn GetDC(window: Handle) -> Handle;
    pub fn LoadCursorW(instance: Handle, name: usize) -> Handle;
    pub fn MonitorFromPoint(point: POINT, flags: u32) -> Handle;
    pub fn MsgWaitForMultipleObjects(count: u32, handles: *const Handle, all: i32, millis: u32, wake: u32) -> u32;
    pub fn PeekMessageW(message: *mut MSG, window: Handle, first: u32, last: u32, remove: u32) -> i32;
    pub fn RegisterRawInputDevices(devices: *const RAWINPUTDEVICE, count: u32, size: u32) -> i32;
    pub fn ReleaseDC(window: Handle, dc: Handle) -> i32;
    pub fn SetProcessDpiAwarenessContext(context: isize) -> i32;
    pub fn SetSystemCursor(cursor: Handle, id: u32) -> i32;
    pub fn SystemParametersInfoW(action: u32, param: u32, data: Handle, flags: u32) -> i32;
}

#[link(name = "gdi32")]
extern "system" {
    pub fn BitBlt(
        to: Handle,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        from: Handle,
        from_x: i32,
        from_y: i32,
        operation: u32,
    ) -> i32;
    pub fn CreateBitmap(width: i32, height: i32, planes: u32, bits: u32, data: *const c_void) -> Handle;
    pub fn CreateCompatibleDC(dc: Handle) -> Handle;
    pub fn CreateDIBSection(
        dc: Handle,
        info: *const BITMAPINFOHEADER,
        usage: u32,
        bits: *mut *mut u32,
        section: Handle,
        offset: u32,
    ) -> Handle;
    pub fn DeleteDC(dc: Handle) -> i32;
    pub fn DeleteObject(object: Handle) -> i32;
    pub fn GdiFlush() -> i32;
    pub fn SelectObject(dc: Handle, object: Handle) -> Handle;
}

#[link(name = "kernel32")]
extern "system" {
    pub fn CreateEventW(security: Handle, manual: i32, initial: i32, name: *const u16) -> Handle;
    pub fn GetLastError() -> u32;
    pub fn SetEvent(event: Handle) -> i32;
    pub fn Sleep(millis: u32);
}

#[link(name = "dwmapi")]
extern "system" {
    pub fn DwmFlush() -> i32;
}

#[link(name = "shcore")]
extern "system" {
    pub fn GetDpiForMonitor(monitor: Handle, kind: u32, x: *mut u32, y: *mut u32) -> i32;
}
