//! The image of the whole dock: the tiles at rest and, on top, the one being moved or stretched.
use super::layout::Place;
use super::menu::{draw_cross, draw_grid, draw_pencil};
use super::position;
use crate::graphics::{are_same, theme, Grid, Image, Pixel, TILE_HEIGHT, TILE_WIDTH};
use std::io;

const MARK_WIDTH: usize = 6;
const BORDER_WIDTH: usize = 4;
/// Length and thickness of the handles of a tile that can be stretched.
const HANDLE_LENGTH: usize = 44;
const HANDLE_WIDTH: usize = 12;
/// Side of the buttons in the corners.
pub const BADGE: usize = 44;

/// Where the canvas goes as it changes.
pub trait Output {
    /// This rectangle changed.
    fn rect(&mut self, image: &Image, x: usize, y: usize, width: usize, height: usize) -> io::Result<()>;
    /// Everything once in a while, in case something wrote over it.
    fn refresh(&mut self, image: &Image) -> io::Result<()>;
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Rect {
    pub x: usize,
    pub y: usize,
    pub width: usize,
    pub height: usize,
}

impl Rect {
    fn overlaps(&self, other: &Rect) -> bool {
        self.x < other.x + other.width
            && other.x < self.x + self.width
            && self.y < other.y + other.height
            && other.y < self.y + self.height
    }

    /// The smallest one that contains both.
    fn union(&self, other: &Rect) -> Rect {
        let (x, y) = (self.x.min(other.x), self.y.min(other.y));
        let right = (self.x + self.width).max(other.x + other.width);
        let bottom = (self.y + self.height).max(other.y + other.height);
        Rect { x, y, width: right - x, height: bottom - y }
    }
}

/// What is drawn on top of the tiles while one is being changed.
pub struct Overlay<'a> {
    /// The tile, if it is in the air.
    pub image: Option<&'a Image>,
    /// The border around it.
    pub border: Rect,
    /// Where it would stay.
    pub target: Option<Rect>,
    /// Whether it shows that its sides can be dragged.
    pub handles: bool,
    /// Whether it has buttons to remove it and to change the size of the dock, and another one to
    /// change its options.
    pub badges: (bool, bool),
}

impl Overlay<'_> {
    /// Everything it can cover.
    fn covers(&self) -> Vec<Rect> {
        [Some(self.border), self.target].into_iter().flatten().collect()
    }

    fn draw(&self, image: &mut Image) {
        if let Some(target) = &self.target {
            draw_border(image, target, MARK_WIDTH, theme().accent);
        }
        if let Some(tile) = self.image {
            image.paste(tile, self.border.x, self.border.y);
        }
        draw_border(image, &self.border, BORDER_WIDTH, theme().bright);
        if self.handles {
            draw_handles(image, &self.border);
        }
        if self.badges.0 {
            draw_cross(image, self.border.x + self.border.width - BADGE, self.border.y, BADGE);
            draw_grid(image, self.border.x, self.border.y + self.border.height - BADGE, BADGE);
        }
        if self.badges.1 {
            draw_pencil(image, self.border.x, self.border.y, BADGE);
        }
    }
}

pub struct Canvas {
    /// The tiles at rest.
    scene: Image,
    /// What is seen: the scene with the overlay.
    pub shown: Image,
    output: Option<Box<dyn Output>>,
    changed: Vec<Rect>,
    /// What the overlay covered the last time.
    covered: Vec<Rect>,
}

impl Canvas {
    pub fn new(grid: &Grid, output: Option<Box<dyn Output>>) -> Canvas {
        let scene = empty_grid(grid);
        Canvas { shown: scene.clone(), scene, output, changed: vec![], covered: vec![] }
    }

    /// Puts an image in the scene. Nothing is sent if it did not change.
    pub fn paste(&mut self, image: &Image, x: usize, y: usize) {
        let mut changed = false;
        for row in 0..image.height {
            let start = (y + row) * self.scene.width + x;
            let line = &mut self.scene.pixels[start..start + image.width];
            if !are_same(line, image.row(row)) {
                line.copy_from_slice(image.row(row));
                changed = true;
            }
        }
        if changed {
            self.changed.push(Rect { x, y, width: image.width, height: image.height });
        }
    }

    /// A piece of the scene.
    pub fn copy(&self, rect: Rect) -> Image {
        let mut image = Image::new(rect.width, rect.height, theme().page);
        for row in 0..rect.height {
            let line = &self.scene.row(rect.y + row)[rect.x..rect.x + rect.width];
            image.pixels[row * rect.width..][..rect.width].copy_from_slice(line);
        }
        image
    }

    /// Leaves the place of a tile as if it was never there.
    pub fn clear_place(&mut self, grid: &Grid, place: Place) {
        let mut image = Image::new(place.span.width(), place.span.height(), theme().page);
        let (left, top) = position(grid, place.cell);
        for cell in place.cells() {
            let (x, y) = position(grid, cell);
            let (x, y) = ((x - left) as i32, (y - top) as i32);
            let radius = theme().corners as i32;
            image.rounded(x, y, TILE_WIDTH as i32, TILE_HEIGHT as i32, radius, theme().empty);
        }
        self.paste(&image, left, top);
    }

    /// Leaves the grid without tiles.
    pub fn clear(&mut self, grid: &Grid) {
        self.scene = empty_grid(grid);
        self.changed = vec![Rect { x: 0, y: 0, width: grid.width, height: grid.height }];
    }

    /// Shows another image instead of the tiles. When it ends, everything has to be drawn again.
    pub fn cover(&mut self, image: Image, everything: bool) -> io::Result<()> {
        let whole = Rect { x: 0, y: 0, width: image.width, height: image.height };
        let has_changed = self.shown != image;
        self.changed = vec![whole];
        self.covered.clear();
        self.shown = image;
        match &mut self.output {
            Some(output) if everything => output.refresh(&self.shown),
            Some(output) if has_changed => output.rect(&self.shown, 0, 0, whole.width, whole.height),
            _ => Ok(()),
        }
    }

    /// Updates what is seen and sends what changed, or everything.
    pub fn show(&mut self, overlay: Option<Overlay>, everything: bool) -> io::Result<()> {
        let covers = overlay.as_ref().map_or(vec![], Overlay::covers);
        let mut changed = std::mem::take(&mut self.changed);
        for rect in self.covered.iter().chain(&covers) {
            add_rect(&mut changed, *rect);
        }
        self.covered = covers;
        for rect in &changed {
            self.restore(rect);
        }
        if let Some(overlay) = overlay {
            overlay.draw(&mut self.shown);
        }
        let Some(output) = &mut self.output else { return Ok(()) };
        if everything {
            return output.refresh(&self.shown);
        }
        for rect in changed {
            output.rect(&self.shown, rect.x, rect.y, rect.width, rect.height)?;
        }
        Ok(())
    }

    fn restore(&mut self, rect: &Rect) {
        for y in rect.y..rect.y + rect.height {
            let line = y * self.scene.width + rect.x..y * self.scene.width + rect.x + rect.width;
            self.shown.pixels[line.clone()].copy_from_slice(&self.scene.pixels[line]);
        }
    }
}

/// Joins the rectangles that overlap, so that nothing is sent twice.
fn add_rect(rects: &mut Vec<Rect>, mut new: Rect) {
    while let Some(i) = rects.iter().position(|rect| rect.overlaps(&new)) {
        new = new.union(&rects.swap_remove(i));
    }
    rects.push(new);
}

fn draw_border(image: &mut Image, rect: &Rect, thickness: usize, color: Pixel) {
    let (x, y) = (rect.x as i32, rect.y as i32);
    image.outline(x, y, rect.width as i32, rect.height as i32, thickness as i32, color);
}

/// A thick line in the middle of each side, and a corner at the bottom right.
fn draw_handles(image: &mut Image, rect: &Rect) {
    let (length, thick) = (HANDLE_LENGTH as i32, HANDLE_WIDTH as i32);
    let (left, top) = (rect.x as i32, rect.y as i32);
    let (right, bottom) = (left + rect.width as i32, top + rect.height as i32);
    let middle_x = (left + right - length) / 2;
    let middle_y = (top + bottom - length) / 2;
    image.pill(middle_x, top, length, thick, theme().bright);
    image.pill(middle_x, bottom - thick, length, thick, theme().bright);
    image.pill(left, middle_y, thick, length, theme().bright);
    image.pill(right - thick, middle_y, thick, length, theme().bright);
    if theme().corners > 0 {
        let radius = length / 2;
        return image.rounded(right - length, bottom - length, length, length, radius, theme().accent);
    }
    image.rect(right - length, bottom - thick, length, thick, theme().accent);
    image.rect(right - thick, bottom - length, thick, length, theme().accent);
}

fn empty_grid(grid: &Grid) -> Image {
    let mut image = Image::new(grid.width, grid.height, theme().page);
    let mut cell = Image::new(TILE_WIDTH, TILE_HEIGHT, theme().empty);
    cell.round(theme().corners, theme().page);
    for column in 0..grid.columns {
        for row in 0..grid.rows {
            let (x, y) = grid.position((column, row));
            image.paste(&cell, x, y);
        }
    }
    image
}

pub fn to_bytes(pixels: &[Pixel]) -> Vec<u8> {
    pixels.iter().flat_map(|pixel| pixel.to_le_bytes()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graphics::{BLACK, WHITE};
    use std::{cell::RefCell, rc::Rc};

    /// A screen that only receives what the canvas says that changed.
    struct Screen(Rc<RefCell<Image>>);
    impl Output for Screen {
        fn rect(&mut self, image: &Image, x: usize, y: usize, width: usize, height: usize) -> io::Result<()> {
            let mut screen = self.0.borrow_mut();
            for i in (y..y + height).flat_map(|y| (x..x + width).map(move |x| y * image.width + x)) {
                screen.pixels[i] = image.pixels[i];
            }
            Ok(())
        }
        fn refresh(&mut self, image: &Image) -> io::Result<()> {
            *self.0.borrow_mut() = image.clone();
            Ok(())
        }
    }

    #[test]
    fn dragging_leaves_no_trace() {
        let grid = Grid::new(1280, 800);
        let screen = Rc::new(RefCell::new(Image::new(1280, 800, BLACK)));
        let mut canvas = Canvas::new(&grid, Some(Box::new(Screen(screen.clone()))));
        canvas.show(None, true).unwrap();
        let before = canvas.shown.clone();
        let tile = Image::new(TILE_WIDTH, TILE_HEIGHT, WHITE);
        for (x, y) in [(0, 0), (30, 40), (700, 90), (1280 - TILE_WIDTH, 800 - TILE_HEIGHT)] {
            let (target_x, target_y) = grid.position((x / 200, y / 200));
            let target = Rect { x: target_x, y: target_y, width: TILE_WIDTH, height: TILE_HEIGHT };
            let border = Rect { x, y, width: TILE_WIDTH, height: TILE_HEIGHT };
            let overlay = Overlay {
                image: Some(&tile),
                border,
                target: Some(target),
                handles: true,
                badges: (true, true),
            };
            canvas.show(Some(overlay), false).unwrap();
            assert!(canvas.shown == *screen.borrow());
            assert_eq!(canvas.shown.pixels[(y + 50) * 1280 + x + 50], WHITE);
        }
        canvas.show(None, false).unwrap();
        assert!(canvas.shown == before && *screen.borrow() == before);
    }
}
