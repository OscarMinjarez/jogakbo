//! Asks the terminal whether it can show images.
use super::Size;
use crate::platform::{read_keys, write_out};
use std::time::{Duration, Instant};

const TIMEOUT: Duration = Duration::from_secs(3);
/// If the terminal has images but does not say the size of its cells.
const USUAL_CELL: Size = (10, 20);

/// Width and height of a cell in pixels, if the terminal supports sixel.
pub fn sixel_cell_size() -> Option<Size> {
    write_out("\x1b[16t\x1b[c"); // size of a cell, and what the terminal can do
    let start = Instant::now();
    let mut reply = String::new();
    while start.elapsed() < TIMEOUT {
        reply += &String::from_utf8_lossy(&read_keys(100)?);
        if let Some(size) = parse_reply(&reply) {
            return size;
        }
    }
    None
}

/// Some once the full reply has arrived.
fn parse_reply(reply: &str) -> Option<Option<Size>> {
    const SIXEL: &str = "4";
    let (_, features) = reply.split_once("\x1b[?")?;
    let (features, _) = features.split_once('c')?;
    if !features.split(';').skip(1).any(|feature| feature == SIXEL) {
        return Some(None);
    }
    Some(Some(parse_cell(reply).unwrap_or(USUAL_CELL)))
}

/// "ESC [ 6 ; height ; width t"
fn parse_cell(reply: &str) -> Option<Size> {
    let (_, size) = reply.split_once("\x1b[6;")?;
    let (height, width) = size.split_once('t')?.0.split_once(';')?;
    let side = |text: &str| text.parse().ok().filter(|side| (1..200).contains(side));
    Some((side(width)?, side(height)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replies() {
        assert_eq!(parse_reply("\x1b[6;24;12t\x1b[?61;4;6c"), Some(Some((12, 24))));
        assert_eq!(parse_reply("\x1b[?61;4c"), Some(Some(USUAL_CELL)));
        assert_eq!(parse_reply("\x1b[?1;2c"), Some(None));
        assert_eq!(parse_reply("\x1b[6;20"), None);
    }
}
