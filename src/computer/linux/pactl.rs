//! Sound through pactl, which works the same with PipeWire and with PulseAudio.
use serde_json::Value;
use std::io::{BufRead, BufReader};
use std::os::unix::process::CommandExt;
use std::process::{Child, Command, Stdio};

/// What a full volume is.
const FULL: f64 = 65536.0;

/// In English and with points in the numbers, whatever the language of the user is.
fn pactl() -> Command {
    command("pactl")
}

/// It does not stay behind when the dock ends, however it ends.
pub fn command(program: &str) -> Command {
    let mut command = Command::new(program);
    unsafe {
        command.pre_exec(|| {
            libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM);
            Ok(())
        });
    }
    command.env_remove("LC_ALL").env("LC_CTYPE", "C.UTF-8").env("LC_NUMERIC", "C").env("LC_MESSAGES", "C");
    command.stdin(Stdio::null()).stderr(Stdio::null());
    command
}

fn read(arguments: &[&str]) -> Option<Value> {
    let output = pactl().arg("--format=json").args(arguments).output().ok()?;
    serde_json::from_slice(&output.stdout).ok()
}

/// "sinks", "sink-inputs", "sources" or "source-outputs".
pub fn list(kind: &str) -> Option<Vec<Value>> {
    match read(&["list", kind])? {
        Value::Array(items) => Some(items),
        _ => None,
    }
}

/// Which output and microphone are the usual ones.
pub fn info() -> Option<Value> {
    read(&["info"])
}

/// what: "sink", "sink-input" or "source".
pub fn set_volume(what: &str, name: &str, percent: u8) {
    let _ = pactl().args([&format!("set-{what}-volume"), name, &format!("{percent}%")]).status();
}

pub fn set_mute(what: &str, name: &str, muted: bool) {
    let muted = if muted { "1" } else { "0" };
    let _ = pactl().args([&format!("set-{what}-mute"), name, muted]).status();
}

/// From 0 to 100: some programs allow more. That of the loudest side.
pub fn percent(item: &Value) -> u8 {
    let sides = item["volume"].as_object().into_iter().flat_map(|sides| sides.values());
    let loudest = sides.filter_map(|side| side["value"].as_f64()).fold(0.0, f64::max);
    (loudest * 100.0 / FULL).round().min(100.0) as u8
}

/// Calls this each time that something changes, until the sound server ends or it returns false.
pub fn watch(mut changed: impl FnMut() -> bool) {
    let mut command = pactl();
    command.arg("subscribe").stdout(Stdio::piped());
    let Ok(mut child) = command.spawn() else { return };
    if let Some(output) = child.stdout.take() {
        let mut lines = BufReader::new(output).lines().map_while(Result::ok);
        // the clients come and go, also each time that pactl is used here
        while lines.by_ref().find(|line| !line.contains(" on client ")).is_some_and(|_| changed()) {}
    }
    end(&mut child);
}

pub fn end(child: &mut Child) {
    let _ = child.kill();
    let _ = child.wait();
}

#[test]
fn volumes() {
    use serde_json::json;
    let volume = |left: u32, right: u32| json!({"volume": {"l": {"value": left}, "r": {"value": right}}});
    assert_eq!(percent(&volume(26214, 13107)), 40);
    assert_eq!(percent(&volume(98304, 98304)), 100);
    assert_eq!(percent(&json!({})), 0);
}
