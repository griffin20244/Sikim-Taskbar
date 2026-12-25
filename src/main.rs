#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(not(target_os = "windows"))]
compile_error!("Sikim Taskbar is a Windows-only application.");

use std::ffi::c_void;
use std::ptr::null;

type Hwnd = *mut c_void;

const SW_HIDE: i32 = 0;
const SW_SHOW: i32 = 5;

#[link(name = "user32")]
extern "system" {
    fn FindWindowW(class_name: *const u16, window_name: *const u16) -> Hwnd;
    fn IsWindowVisible(hwnd: Hwnd) -> i32;
    fn ShowWindow(hwnd: Hwnd, command: i32) -> i32;
}

fn main() {
    // "Shell_TrayWnd" is the class name of the primary Windows taskbar.
    let class_name: Vec<u16> = "Shell_TrayWnd"
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();

    unsafe {
        let taskbar = FindWindowW(class_name.as_ptr(), null());

        // If the taskbar window cannot be found, exit quietly.
        if taskbar.is_null() {
            return;
        }

        let command = if IsWindowVisible(taskbar) != 0 {
            SW_HIDE
        } else {
            SW_SHOW
        };

        ShowWindow(taskbar, command);
    }
}
