//! Windows: ShellExecuteW with the verb "open", which hands a path or a link to its handler.
#![allow(unsafe_code, reason = "ShellExecuteW is a foreign call")]

use super::super::apartment::Apartment;
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::{HSTRING, PCWSTR, w};

/// ShellExecuteW answers a number above this one when it opened the target.
const OPENED_ABOVE: usize = 32;

pub(super) fn open(target: &std::ffi::OsStr) -> bool {
    // Shell extensions the call may reach expect COM on the thread.
    let Ok(_apartment) = Apartment::enter() else {
        return false;
    };
    let target = HSTRING::from(target);
    // SAFETY: every string lives for the call; no parameters, folder or owner window.
    let answer = unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            &target,
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        )
    };
    answer.0.addr() > OPENED_ABOVE
}
