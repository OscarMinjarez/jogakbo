//! How a screen is split into tiles.
use super::{GAP, MARGIN, TILE_HEIGHT, TILE_WIDTH};

/// As many tiles as fit, centered.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Grid {
    pub width: usize,
    pub height: usize,
    pub columns: usize,
    pub rows: usize,
    pub margin_x: usize,
    pub margin_y: usize,
}

impl Grid {
    pub fn new(width: usize, height: usize) -> Grid {
        let columns = tiles_that_fit(width, TILE_WIDTH);
        let rows = tiles_that_fit(height, TILE_HEIGHT);
        Grid {
            width,
            height,
            columns,
            rows,
            margin_x: margin(width, columns, TILE_WIDTH),
            margin_y: margin(height, rows, TILE_HEIGHT),
        }
    }

    /// Pixel where a cell starts.
    pub fn position(&self, (column, row): (usize, usize)) -> (usize, usize) {
        (self.margin_x + column * (TILE_WIDTH + GAP), self.margin_y + row * (TILE_HEIGHT + GAP))
    }
}

fn tiles_that_fit(length: usize, tile: usize) -> usize {
    (length + GAP).saturating_sub(2 * MARGIN) / (tile + GAP)
}

fn margin(length: usize, tiles: usize, tile: usize) -> usize {
    (length + GAP).saturating_sub(tiles * (tile + GAP)) / 2
}
