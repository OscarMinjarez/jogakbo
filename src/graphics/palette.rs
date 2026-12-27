//! The colors of the drawings, which are always the same, and those of the usual theme.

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

/// Behind Claude, whatever the theme is, and its floor.
pub const BACKGROUND: Pixel = rgb(0x191919);
pub const GROUND: Pixel = rgb(0x303030);
pub const BORDER: Pixel = rgb(0x404040);

pub const ORANGE: Pixel = rgb(0xd97757);
pub const GREEN: Pixel = rgb(0x7fb77e);
pub const YELLOW: Pixel = rgb(0xf2c14e);
pub const RED: Pixel = rgb(0xe0564a);
pub const BLUE: Pixel = rgb(0x6db3f2);
pub const PINK: Pixel = rgb(0xf29bb7);

/// From the first color to the second one, from 0 to 100.
pub fn mix(from: Pixel, to: Pixel, percent: u32) -> Pixel {
    blend(from, to, (percent * 255 + 50) / 100)
}

/// One color over another that is not transparent, with this opacity, from 0 to 255.
pub fn blend(below: Pixel, above: Pixel, opacity: u32) -> Pixel {
    let channel = |shift: u32| {
        let (below, above) = (below >> shift & 255, above >> shift & 255);
        ((above * opacity + below * (255 - opacity) + 127) / 255) << shift
    };
    BLACK | channel(16) | channel(8) | channel(0)
}
