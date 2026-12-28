//! With a chosen number of tiles, the dock is made larger or smaller to fill the screen.
use crate::graphics::{theme, Image, Scaler};

pub struct Placement {
    scaler: Scaler,
    /// Where it starts on the screen, to be in the middle.
    left: usize,
    top: usize,
    width: usize,
    height: usize,
}

/// First column and row, width and height.
pub type Area = (usize, usize, usize, usize);

impl Placement {
    pub fn new(dock: (usize, usize), (width, height): (usize, usize)) -> Placement {
        let scaler = Scaler::filling(dock, (width, height));
        let (left, top) = ((width - scaler.to.0) / 2, (height - scaler.to.1) / 2);
        Placement { scaler, left, top, width, height }
    }

    /// Everything the screen shows, still empty.
    pub fn blank(&self) -> Image {
        Image::new(self.width, self.height, theme().page)
    }

    /// Updates what the screen shows with an area of the dock. Returns the area that changed.
    pub fn update(&self, image: &Image, (x, y, width, height): Area, whole: &mut Image) -> Area {
        let mut result = vec![theme().page; self.scaler.to.0 * self.scaler.to.1];
        let (columns, rows) = self.scaler.update(&image.pixels, x..x + width, y..y + height, &mut result);
        for row in rows.clone() {
            let line = &result[row * self.scaler.to.0..][columns.clone()];
            let start = (self.top + row) * self.width + self.left + columns.start;
            whole.pixels[start..start + line.len()].copy_from_slice(line);
        }
        (self.left + columns.start, self.top + rows.start, columns.len(), rows.len())
    }

    /// Point of the dock under a point of the screen.
    pub fn point(&self, (x, y): (i32, i32)) -> (i32, i32) {
        self.scaler.point((x - self.left as i32, y - self.top as i32))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graphics::{Grid, WHITE};

    /// Something drawn in the dock is seen where a finger finds it, and nowhere else.
    #[test]
    fn what_is_seen_is_what_is_touched() {
        for screen in [(1280, 800), (1920, 1080), (800, 1280), (600, 1024)] {
            let dock = Grid::size_for(4, 7);
            let placement = Placement::new(dock, screen);
            let mut whole = placement.blank();
            let mut image = Image::new(dock.0, dock.1, theme().page);
            image.rect(200, 300, 120, 90, WHITE);
            let (left, top, width, height) = placement.update(&image, (200, 300, 120, 90), &mut whole);
            assert!(left + width <= screen.0 && top + height <= screen.1);
            for (y, x) in (0..screen.1).step_by(7).flat_map(|y| (0..screen.0).step_by(7).map(move |x| (y, x)))
            {
                let (dock_x, dock_y) = placement.point((x as i32, y as i32));
                let is_inside = (203..317).contains(&dock_x) && (303..387).contains(&dock_y);
                let is_outside = !(197..323).contains(&dock_x) || !(297..393).contains(&dock_y);
                let color = whole.row(y)[x];
                assert!(!is_inside || color == WHITE, "{screen:?} {x},{y}");
                assert!(!is_outside || color == theme().page, "{screen:?} {x},{y}");
            }
        }
    }
}
