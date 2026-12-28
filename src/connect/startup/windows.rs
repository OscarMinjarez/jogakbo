//! In the list of the user of what Windows opens: Settings > Apps > Startup shows it.
use crate::computer::NO_WINDOW;
use crate::connect::BACKGROUND;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::{env, io};

const KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
const NAME: &str = "Jogakbo";

pub fn add(program: &Path) -> io::Result<()> {
    if run(&["add", KEY, "/v", NAME, "/t", "REG_SZ", "/d", &entry(program), "/f"])? {
        Ok(())
    } else {
        Err(io::Error::other(KEY))
    }
}

pub fn remove() -> io::Result<()> {
    if !is_on() || run(&["delete", KEY, "/v", NAME, "/f"])? {
        Ok(())
    } else {
        Err(io::Error::other(KEY))
    }
}

pub fn is_on() -> bool {
    run(&["query", KEY, "/v", NAME]).unwrap_or(false)
}

/// A terminal program always gets a window, unless something opens it without one.
fn entry(program: &Path) -> String {
    let conhost = system().join("conhost.exe");
    format!("\"{}\" --headless \"{}\" send {BACKGROUND}", conhost.display(), program.display())
}

fn system() -> PathBuf {
    PathBuf::from(env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into())).join("System32")
}

fn run(arguments: &[&str]) -> io::Result<bool> {
    let mut command = Command::new(system().join("reg.exe"));
    command.args(arguments).creation_flags(NO_WINDOW);
    command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    Ok(command.status()?.success())
}
