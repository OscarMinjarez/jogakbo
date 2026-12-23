//! What is known about a screen.
use super::{GAP, MARGIN, TILE_HEIGHT, TILE_WIDTH};

/// Millimeters that a tile should be wide.
const TILE_MILLIMETERS: f64 = 22.0;

/// Only the framebuffer uses the row length, the bits, the channels and the offsets.
#[derive(Clone)]
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub struct Mode {
    pub width: usize,
    pub height: usize,
    /// 0 if unknown.
    pub millimeters: usize,
    /// Bytes from one row to the next.
    pub row_bytes: usize,
    pub bits: usize,
    /// Position and bits of red, green and blue in a pixel.
    pub channels: [(u32, u32); 3],
    /// Where the visible part starts.
    pub offset_x: usize,
    pub offset_y: usize,
}

impl Mode {
    /// With usual colors, for a screen that is not there.
    pub fn simulated(width: usize, height: usize, millimeters: usize) -> Mode {
        let channels = [(16, 8), (8, 8), (0, 8)];
        Mode {
            width,
            height,
            millimeters,
            row_bytes: width * 4,
            bits: 32,
            channels,
            offset_x: 0,
            offset_y: 0,
        }
    }

    /// For the tiles to have a comfortable size, always leaving room for the music.
    pub fn automatic_scale(&self) -> usize {
        let shortest = self.width.min(self.height);
        let scale = if self.millimeters > 0 {
            let pixels_per_millimeter = self.width as f64 / self.millimeters as f64;
            (pixels_per_millimeter * TILE_MILLIMETERS / TILE_WIDTH as f64).round_ties_even() as usize
        } else {
            shortest / 1000
        };
        scale.min(shortest / (2 * (MARGIN + TILE_HEIGHT) + GAP)).max(1)
    }
}

#[cfg(test)]
mod tests {
    use super::super::Grid;
    use super::*;

    #[test]
    fn scale_and_grid() {
        for ((width, height, millimeters), expected) in [
            ((720, 1280, 62), (1, 3, 6)),
            ((1080, 2340, 68), (2, 2, 5)),
            ((1920, 1080, 520), (1, 10, 5)),
            ((3840, 2160, 0), (2, 10, 5)),
            ((800, 480, 154), (1, 4, 2)),
            ((480, 320, 73), (1, 2, 1)),
            ((128, 64, 0), (1, 0, 0)),
        ] {
            let scale = Mode::simulated(width, height, millimeters).automatic_scale();
            let grid = Grid::new(width / scale, height / scale);
            assert_eq!((scale, grid.columns, grid.rows), expected, "{width}x{height}");
        }
        let grid = Grid::new(1280, 800);
        assert_eq!((grid.columns, grid.rows, grid.margin_x, grid.margin_y), (7, 4, 16, 16));
    }
}
