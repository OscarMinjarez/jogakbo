//! How a screen is split into tiles.
use super::{GAP, MARGIN, TILE_HEIGHT, TILE_WIDTH};

/// More could not be seen.
pub const MAX_COLUMNS: usize = 14;
pub const MAX_ROWS: usize = 10;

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

    /// Width and height, in pixels, for this many tiles.
    pub fn size_for(columns: usize, rows: usize) -> (usize, usize) {
        let side = |count: usize, tile: usize| count * (tile + GAP) - GAP + 2 * MARGIN;
        (side(columns, TILE_WIDTH), side(rows, TILE_HEIGHT))
    }

    /// "7x4": columns and rows.
    pub fn parse_count(text: &str) -> Option<(usize, usize)> {
        let (columns, rows) = text.split_once('x')?;
        let side = |text: &str, max| text.trim().parse().ok().filter(|count| (1..=max).contains(count));
        Some((side(columns, MAX_COLUMNS)?, side(rows, MAX_ROWS)?))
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

#[test]
fn chosen_count() {
    for (columns, rows) in [(1, 1), (7, 4), (4, 7), (MAX_COLUMNS, MAX_ROWS)] {
        let (width, height) = Grid::size_for(columns, rows);
        let grid = Grid::new(width, height);
        assert_eq!((grid.columns, grid.rows), (columns, rows));
    }
    assert_eq!(Grid::size_for(7, 4), (1280, 800));
    assert_eq!(Grid::parse_count("7x4"), Some((7, 4)));
    for bad in ["", "auto", "7", "0x4", "7x99", "7x4x2"] {
        assert_eq!(Grid::parse_count(bad), None);
    }
}
