//! Opens programs of this PC from the dock.
use std::thread;
use windows::core::{w, PCWSTR};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

/// Only what is in this list: a device cannot ask for anything else.
fn address(name: &str) -> Option<PCWSTR> {
    Some(match name {
        "whatsapp" => w!("whatsapp://"),
        "discord" => w!("discord://-/channels/@me"),
        "spotify" => w!("spotify:"),
        "tasks" => w!("taskmgr.exe"),
        _ => return None,
    })
}

/// In its own thread, because Windows can take a while.
pub fn open(name: &'static str) {
    thread::spawn(move || {
        if let Some(address) = address(name) {
            unsafe {
                ShellExecuteW(None, w!("open"), address, None, None, SW_SHOWNORMAL);
            }
        }
    });
}

#[test]
fn everything_that_can_be_asked_has_an_address() {
    assert!(crate::input::PROGRAMS.iter().all(|name| address(name).is_some()));
}
