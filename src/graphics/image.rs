//! An image in memory.
use super::palette::{Pixel, CLEAR};
use super::png;

#[derive(Clone, PartialEq)]
pub struct Image {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<Pixel>,
}

impl Image {
    pub fn new(width: usize, height: usize, color: Pixel) -> Image {
        Image { width, height, pixels: vec![color; width * height] }
    }

    pub fn row(&self, y: usize) -> &[Pixel] {
        &self.pixels[y * self.width..(y + 1) * self.width]
    }

    /// Filled rectangle; whatever falls outside is clipped.
    pub fn rect(&mut self, x: i32, y: i32, width: i32, height: i32, color: Pixel) {
        let left = x.max(0);
        let right = (x + width).min(self.width as i32);
        if right <= left {
            return;
        }
        for y in y.max(0)..(y + height).min(self.height as i32) {
            let start = y as usize * self.width;
            self.pixels[start + left as usize..start + right as usize].fill(color);
        }
    }

    pub fn dot(&mut self, x: i32, y: i32, color: Pixel) {
        self.rect(x, y, 1, 1, color);
    }

    /// Only the outline of a rectangle, drawn inwards.
    pub fn frame(&mut self, x: i32, y: i32, width: i32, height: i32, thickness: i32, color: Pixel) {
        self.rect(x, y, width, thickness, color);
        self.rect(x, y + height - thickness, width, thickness, color);
        self.rect(x, y, thickness, height, color);
        self.rect(x + width - thickness, y, thickness, height, color);
    }

    /// Draws rows of letters, each one a pixel of the color it stands for.
    pub fn letters(&mut self, x: i32, y: i32, rows: &str, color: impl Fn(u8) -> Option<Pixel>) {
        for (row, letters) in rows.lines().enumerate() {
            for (column, letter) in letters.bytes().enumerate() {
                if let Some(color) = color(letter) {
                    self.dot(x + column as i32, y + row as i32, color);
                }
            }
        }
    }

    /// Copies another image on top, skipping its transparent pixels.
    pub fn paste(&mut self, other: &Image, x: usize, y: usize) {
        let width = other.width.min(self.width.saturating_sub(x));
        for row in 0..other.height.min(self.height.saturating_sub(y)) {
            let start = (y + row) * self.width + x;
            for (pixel, &new) in self.pixels[start..start + width].iter_mut().zip(other.row(row)) {
                if new != CLEAR {
                    *pixel = new;
                }
            }
        }
    }

    /// Each pixel becomes a square of this many.
    pub fn upscale(&self, scale: usize) -> Image {
        let mut pixels = Vec::with_capacity(self.pixels.len() * scale * scale);
        for y in 0..self.height * scale {
            let row = self.row(y / scale);
            pixels.extend(row.iter().flat_map(|&pixel| std::iter::repeat_n(pixel, scale)));
        }
        Image { width: self.width * scale, height: self.height * scale, pixels }
    }

    pub fn png(&self) -> Vec<u8> {
        png::encode(self)
    }
}
