//! Opens programs of this PC from the dock.
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::thread;

/// The task managers of the usual desktops; the first one that is installed is opened.
const TASK_MANAGERS: [&str; 9] = [
    "plasma-systemmonitor",
    "gnome-system-monitor",
    "resources",
    "missioncenter",
    "xfce4-taskmanager",
    "mate-system-monitor",
    "qps",
    "lxtask",
    "ksysguard",
];

/// The address that opens the program and, if it is not installed, its page.
/// Only what is in this list: a device cannot ask for anything else.
fn addresses(name: &str) -> Option<(&'static str, &'static str)> {
    Some(match name {
        "whatsapp" => ("whatsapp://", "https://web.whatsapp.com"),
        "discord" => ("discord://-/channels/@me", "https://discord.com/channels/@me"),
        "spotify" => ("spotify:", "https://open.spotify.com"),
        _ => return None,
    })
}

/// In its own thread, which waits for the program to end.
pub fn open(name: &'static str) {
    thread::spawn(move || {
        if let Some((program, page)) = addresses(name) {
            super::notices::forget(name);
            run("xdg-open", &[if has_program(program) { program } else { page }]);
        } else if name == "tasks" {
            let _ = TASK_MANAGERS.iter().any(|program| run(program, &[]));
        }
    });
}

/// Whether some program opens this kind of address.
fn has_program(address: &str) -> bool {
    let kind = format!("x-scheme-handler/{}", address.split(':').next().unwrap_or(""));
    let output = Command::new("xdg-mime").args(["query", "default", &kind]).stderr(Stdio::null()).output();
    output.is_ok_and(|output| !output.stdout.trim_ascii().is_empty())
}

/// False if it is not installed. In its own group, so that it stays open without this terminal.
fn run(program: &str, arguments: &[&str]) -> bool {
    let mut command = Command::new(program);
    command.args(arguments).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).process_group(0);
    command.status().is_ok()
}

#[test]
fn everything_that_can_be_asked_is_known() {
    assert!(crate::input::PROGRAMS.iter().all(|name| *name == "tasks" || addresses(name).is_some()));
}
