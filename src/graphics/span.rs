//! How many cells a tile takes.
use super::{ART_HEIGHT, ART_SCALE, FOOTER_HEIGHT, GAP, TILE_HEIGHT, TILE_WIDTH};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Span {
    pub columns: usize,
    pub rows: usize,
}

/// How a drawing fits in a tile: the footer goes below it.
pub struct ArtSize {
    /// Real pixels of each fat pixel.
    pub scale: usize,
    /// Size in fat pixels.
    pub width: usize,
    pub height: usize,
}

impl Span {
    pub const fn new(columns: usize, rows: usize) -> Span {
        Span { columns, rows }
    }

    /// In pixels.
    pub fn width(self) -> usize {
        self.columns * (TILE_WIDTH + GAP) - GAP
    }

    pub fn height(self) -> usize {
        self.rows * (TILE_HEIGHT + GAP) - GAP
    }

    pub fn footer_top(self) -> usize {
        self.height() - FOOTER_HEIGHT
    }

    /// The drawing grows with the tile, as long as this many columns of it still fit.
    pub fn art(self, columns: usize) -> ArtSize {
        let times = (self.columns / columns).min(self.rows).max(1);
        let scale = ART_SCALE * times;
        let height = (self.footer_top().div_ceil(scale)).max(ART_HEIGHT);
        ArtSize { scale, width: self.width().div_ceil(scale), height }
    }
}
