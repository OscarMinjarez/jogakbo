//! What differs between systems: the terminal, the local hour and the language.
#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

#[cfg(unix)]
pub use unix::*;
#[cfg(windows)]
pub use windows::*;

use std::io::Write;
use std::sync::atomic::{AtomicBool, Ordering};

/// The window was closed: whoever reads the keys ends, and everything is left as it was.
static CLOSING: AtomicBool = AtomicBool::new(false);

/// Another screen, without cursor, with a title and with the mouse.
const ENTER: &str = "\x1b[?1049h\x1b[?25l\x1b]0;Jogakbo\x07\x1b[?1002h\x1b[?1006h";
const LEAVE: &str = "\x1b[?1006l\x1b[?1002l\x1b[0m\x1b[?25h\x1b[?1049l";
/// A new blank screen: after a resize, clearing it leaves pieces of old images in some terminals.
pub const RENEW: &str = "\x1b[0m\x1b[?1049l\x1b[?1049h\x1b[?25l\x1b[2J";

fn is_closing() -> bool {
    CLOSING.load(Ordering::Relaxed)
}

fn start_closing() {
    CLOSING.store(true, Ordering::Relaxed);
}

/// False if the terminal is gone.
pub fn write_out(text: &str) -> bool {
    let mut output = std::io::stdout().lock();
    output.write_all(text.as_bytes()).and_then(|_| output.flush()).is_ok()
}
