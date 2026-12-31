//! This computer: its folders, its own dock and, on Windows and Linux, the data it sends.
#[cfg(any(windows, target_os = "linux"))]
mod apps;
#[cfg(windows)]
mod feeder;
mod hooks;
mod launch;
#[cfg(target_os = "linux")]
mod linux;
mod local;
#[cfg(windows)]
mod microphone;
#[cfg(windows)]
mod mixer;
#[cfg(windows)]
mod open;
#[cfg(windows)]
mod processes;
#[cfg(any(windows, target_os = "linux"))]
mod repeat;
#[cfg(windows)]
mod rhythm;
mod scripts;
#[cfg(any(windows, target_os = "linux"))]
mod send;
#[cfg(windows)]
mod voice;

#[cfg(windows)]
pub use feeder::NO_WINDOW;
pub use hooks::show_hooks;
#[cfg(target_os = "linux")]
use linux::{feeder, mixer, open, processes};
pub use local::Local;
#[cfg(any(windows, target_os = "linux"))]
pub use send::send;

use crate::RUN;
use std::path::{Path, PathBuf};
use std::{env, fs};

pub const SYSTEM_CONFIG: &str = "/etc/jogakbo.conf";
/// The tiles and the themes of the screen of a device.
pub const SYSTEM_HOME: &str = "/etc/jogakbo";

/// Does in this PC what was touched in the dock.
#[cfg(any(windows, target_os = "linux"))]
fn obey(command: crate::input::Command, mixer: &mixer::Mixer, apps: &apps::Apps) {
    match command {
        crate::input::Command::Open(program) => open::open(program),
        crate::input::Command::ListApps => apps.ask(),
        #[cfg(target_os = "linux")]
        crate::input::Command::Media(action) => linux::players::ask(action),
        command => mixer.ask(command),
    }
}

/// Folder of the user for the data of the dock. claude-hook.sh looks for it too.
pub fn user_dir() -> PathBuf {
    let variable = if cfg!(windows) { "LOCALAPPDATA" } else { "HOME" };
    let base = env::var_os(variable).filter(|value| !value.is_empty());
    let base = base.map_or_else(env::temp_dir, PathBuf::from);
    base.join(if cfg!(windows) { "jogakbo" } else { ".local/state/jogakbo" })
}

fn user_config() -> PathBuf {
    user_dir().join("jogakbo.conf")
}

/// Where the data arrives: the folder of the service if it is installed, otherwise that of the
/// user.
pub fn run_dir() -> PathBuf {
    let service = Path::new(RUN);
    if cfg!(target_os = "linux") && service.is_dir() {
        service.into()
    } else {
        user_dir().join("run")
    }
}

/// jogakbo.conf of the user, or that of the whole system.
pub fn config_text() -> String {
    fs::read_to_string(user_config()).or_else(|_| fs::read_to_string(SYSTEM_CONFIG)).unwrap_or_default()
}
