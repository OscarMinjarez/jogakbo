//! The tiles. Each one reads its data from a file and draws itself in the size it is asked for.
pub mod claude;
pub mod custom;
mod hearts;
pub mod messages;
mod mic;
pub mod music;
pub mod pc;
pub mod pet;
mod volume;
mod weather;

pub use custom::Custom;
pub use messages::Messages;
pub use mic::Mic;
pub use music::Music;
pub use pc::Pc;
pub use pet::Pet;
pub use volume::Volume;
pub use weather::Weather;

use crate::graphics::{theme, Font, Image, Pixel, Span, FOOTER_HEIGHT};
use serde_json::Value;
use std::time::{SystemTime, UNIX_EPOCH};
use std::{fs, path::Path};

/// Height of a line of small text.
const LINE_HEIGHT: usize = 22;

/// Steps that the reaction of a tile to a touch takes.
pub const REACTION_STEPS: i32 = 14;

pub fn seconds(time: SystemTime) -> f64 {
    time.duration_since(UNIX_EPOCH).map_or(0.0, |elapsed| elapsed.as_secs_f64())
}

pub fn modified(path: &Path) -> Option<SystemTime> {
    fs::metadata(path).ok()?.modified().ok()
}

pub fn load_json(path: &Path) -> Option<Value> {
    serde_json::from_slice(&fs::read(path).ok()?).ok()
}

fn new_tile(span: Span) -> Image {
    Image::new(span.width(), span.height(), theme().background)
}

/// The line of text at the bottom of a tile.
fn draw_footer(tile: &mut Image, font: &Font, text: &str, color: Pixel) {
    let text = font.cut(text, tile.width);
    let footer = font.centered(&text, tile.width, FOOTER_HEIGHT, color, theme().ground);
    tile.paste(&footer, 0, tile.height - FOOTER_HEIGHT);
}
