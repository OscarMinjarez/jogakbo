//! The colors shared by several tiles.

/// 0xAARRGGBB; 0 is transparent.
pub type Pixel = u32;

pub const fn rgb(color: u32) -> Pixel {
    0xff00_0000 | color
}

pub const CLEAR: Pixel = 0;
pub const BLACK: Pixel = rgb(0x000000);
pub const WHITE: Pixel = rgb(0xecf5fb);
pub const GRAY: Pixel = rgb(0x707070);
pub const TEXT: Pixel = rgb(0xc9c5bd);

/// A cell without a tile.
pub const EMPTY: Pixel = rgb(0x0e0e0e);
pub const BACKGROUND: Pixel = rgb(0x191919);
/// The footer of the tiles.
pub const GROUND: Pixel = rgb(0x303030);
pub const BORDER: Pixel = rgb(0x404040);

pub const ORANGE: Pixel = rgb(0xd97757);
pub const GREEN: Pixel = rgb(0x7fb77e);
pub const YELLOW: Pixel = rgb(0xf2c14e);
pub const RED: Pixel = rgb(0xe0564a);
