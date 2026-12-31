//! Everything needed to draw: images, colors, letters and the grid of tiles.
pub mod font;
mod grid;
mod icon;
mod image;
mod mode;
mod palette;
mod png;
mod scale;
mod smooth;
mod span;
pub mod theme;

pub use font::Font;
pub use grid::{Grid, MAX_COLUMNS, MAX_ROWS};
pub use icon::icon;
pub use image::{are_same, Image};
pub use mode::Mode;
pub use palette::*;
pub use scale::Scaler;
pub use span::Span;
pub use theme::theme;

/// Size of a tile, in pixels.
pub const TILE_WIDTH: usize = 168;
pub const TILE_HEIGHT: usize = 183;
/// Space between tiles, and the least there is around them.
pub const GAP: usize = 12;
pub const MARGIN: usize = 16;

/// The drawings are made of fat pixels: each one is this many real ones.
pub const ART_SCALE: usize = 3;
/// Size of the drawing of a tile, in fat pixels. The footer goes below.
pub const ART_WIDTH: usize = TILE_WIDTH / ART_SCALE;
pub const ART_HEIGHT: usize = 54;
pub const FOOTER_HEIGHT: usize = TILE_HEIGHT - ART_HEIGHT * ART_SCALE;
