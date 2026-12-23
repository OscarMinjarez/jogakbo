//! Reads music, weather, messages and usage from Windows, with the script sender.ps1.
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::{Child, ChildStdout, Command, Stdio};
use std::{env, fs, process};

pub const NO_WINDOW: u32 = 0x0800_0000;
const SCRIPT: &str = include_str!("../../scripts/sender.ps1");
const POWERSHELL: &str = r"System32\WindowsPowerShell\v1.0\powershell.exe";

/// It ends when this is dropped, or when this program does.
pub struct Feeder(Child);

impl Feeder {
    /// Its output has one line of JSON for each thing.
    pub fn start(dir: &Path) -> Option<(Feeder, ChildStdout)> {
        let script = dir.join("sender.ps1");
        fs::write(&script, SCRIPT).ok()?;
        let powershell = Path::new(&env::var_os("SystemRoot")?).join(POWERSHELL);
        let mut child = Command::new(powershell)
            .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-File"])
            .arg(&script)
            .args(["-Stdout", "-Owner", &process::id().to_string()])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .creation_flags(NO_WINDOW)
            .spawn()
            .ok()?;
        let output = child.stdout.take()?;
        Some((Feeder(child), output))
    }

    pub fn is_running(&mut self) -> bool {
        matches!(self.0.try_wait(), Ok(None))
    }
}

impl Drop for Feeder {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
