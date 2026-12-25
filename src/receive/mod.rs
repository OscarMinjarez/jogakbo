//! What arrives, over SSH or from this computer: the activity of Claude (claude-in) and
//! everything else (feed-in). It is checked and stored in files that the tiles read.
pub mod base64;
mod check;
mod claude;
mod feed;

pub use claude::claude_in;
#[cfg(any(windows, target_os = "linux"))]
pub use feed::feed;
pub use feed::feed_in;

use std::path::Path;
use std::time::Duration;
use std::{fs, io, thread};

/// Replaces a file at once, so that nobody reads it halfway.
fn store(run: &Path, name: &str, text: &str) -> io::Result<()> {
    const RETRIES: u32 = 10; // on Windows another program may be looking at the file
    let temporary = run.join(format!(".n-{}-{}", name.trim_start_matches('.'), std::process::id()));
    fs::write(&temporary, text)?;
    let mut result = fs::rename(&temporary, run.join(name));
    for _ in 0..RETRIES {
        if result.is_ok() || !cfg!(windows) {
            break;
        }
        thread::sleep(Duration::from_millis(10));
        result = fs::rename(&temporary, run.join(name));
    }
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}
