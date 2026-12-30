//! feed-in: the lines with music, weather, messages, usage, programs and volume.
use super::{check::check, store};
use std::{io::Read, path::Path};

const MAX_LINE: usize = 200_000;
/// If the PC goes away silently, the connection is closed after this long.
#[cfg(unix)]
const SILENCE_MILLISECONDS: u64 = 40_000;

/// From the PC, over SSH.
pub fn feed_in() -> Result<(), String> {
    let run = crate::computer::run_dir();
    #[cfg(target_os = "linux")]
    crate::device::pipes::send_commands_back(&run);
    #[cfg(unix)]
    let is_alive = || crate::platform::input_ready(SILENCE_MILLISECONDS);
    #[cfg(windows)]
    let is_alive = || true;
    feed(std::io::stdin().lock(), &run, is_alive)
}

/// Stores each valid line until the source ends or is no longer alive.
pub fn feed(mut source: impl Read, run: &Path, is_alive: impl Fn() -> bool) -> Result<(), String> {
    let mut pending = Vec::new();
    let mut buffer = vec![0; 65536];
    while is_alive() {
        let count = source.read(&mut buffer).map_err(|e| e.to_string())?;
        if count == 0 {
            break;
        }
        pending.extend_from_slice(&buffer[..count]);
        if pending.len() > MAX_LINE {
            return Err("feed-in: line too long".into());
        }
        while let Some(end) = pending.iter().position(|&byte| byte == b'\n') {
            let line: Vec<u8> = pending.drain(..=end).collect();
            if let Some((name, data)) = check(&line) {
                store(run, name, &data.to_string()).map_err(|e| format!("feed-in: {e}"))?;
            }
        }
    }
    Ok(())
}
