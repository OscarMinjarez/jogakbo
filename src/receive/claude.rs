//! claude-in: the hook of Claude Code, or of another AI, says what a session is doing.
use super::store;
use crate::computer::run_dir;
use std::fs::{self, File, OpenOptions};
use std::path::Path;
use std::time::{Duration, Instant};
use std::{io, thread};

const MAX_LENGTH: usize = 64;
const LOCK_SECONDS: u64 = 2;

/// claude-in <session> <state> <milliseconds> [previous state, or "none"] [AI]
/// Notices that arrive late are dropped.
pub fn claude_in(arguments: &[String]) -> Result<(), String> {
    let argument = |i: usize| arguments.get(i).map_or("", String::as_str);
    let (session, state, time, previous) = (argument(0), argument(1), argument(2), argument(3));
    let ai = Some(argument(4)).filter(|ai| !ai.is_empty()).unwrap_or("claude");
    let time: u64 = time.parse().map_err(|_| "claude-in: bad time")?;
    if session.is_empty() || state.is_empty() || ![session, state, previous, ai].into_iter().all(is_simple) {
        return Err("claude-in: bad data".into());
    }
    let error = |e: io::Error| format!("claude-in: {e}");
    let run = run_dir();
    let _lock = lock(&run)?;

    let time_file = format!(".t-{session}");
    let last_time =
        fs::read_to_string(run.join(&time_file)).ok().and_then(|text| text.trim().parse::<u64>().ok());
    if last_time.is_some_and(|last| last > time) {
        return Ok(());
    }
    store(&run, &time_file, &time.to_string()).map_err(error)?;
    if state == "end" {
        let _ = fs::remove_file(run.join(session));
        return Ok(());
    }
    store(
        &run,
        session,
        &format!("{state} {time} {} {ai}\n", if previous.is_empty() { "none" } else { previous }),
    )
    .map_err(error)
}

/// Only letters and digits: these texts become names of files.
fn is_simple(text: &str) -> bool {
    text.len() <= MAX_LENGTH && text.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
}

/// One notice at a time. It lasts as long as the file is open.
fn lock(run: &Path) -> Result<File, String> {
    let path = run.join(".lock");
    // reading is enough: it works even if another user created it
    let file = File::open(&path)
        .or_else(|_| OpenOptions::new().create(true).append(true).open(&path))
        .map_err(|e| format!("claude-in: {e}"))?;
    let start = Instant::now();
    while file.try_lock().is_err() {
        if start.elapsed() > Duration::from_secs(LOCK_SECONDS) {
            return Err("claude-in: busy".into());
        }
        thread::sleep(Duration::from_millis(10));
    }
    Ok(file)
}
