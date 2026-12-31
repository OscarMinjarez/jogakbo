//! An image in memory.
use super::palette::{blend, Pixel, CLEAR};
use super::{png, smooth, theme};

#[derive(Clone, PartialEq)]
pub struct Image {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<Pixel>,
}

/// The same as "==", that with musl goes byte by byte and takes longer than drawing.
pub fn are_same(one: &[Pixel], other: &[Pixel]) -> bool {
    const TOGETHER: usize = 64;
    let is_same = |(one, other): (&[Pixel], &[Pixel])| {
        one.iter().zip(other).fold(0, |difference, (a, b)| difference | (a ^ b)) == 0
    };
    one.len() == other.len() && one.chunks(TOGETHER).zip(other.chunks(TOGETHER)).all(is_same)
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

    /// Copies another image on top. What is a bit transparent is mixed.
    pub fn paste(&mut self, other: &Image, x: usize, y: usize) {
        let width = other.width.min(self.width.saturating_sub(x));
        for row in 0..other.height.min(self.height.saturating_sub(y)) {
            let start = (y + row) * self.width + x;
            for (pixel, &new) in self.pixels[start..start + width].iter_mut().zip(other.row(row)) {
                match new >> 24 {
                    255 => *pixel = new,
                    0 => {}
                    // over nothing, it is still a bit transparent
                    _ if *pixel == CLEAR => *pixel = new,
                    opacity => *pixel = blend(*pixel, new, opacity),
                }
            }
        }
    }

    /// A drawing in its real size: with squares, or with curves if the theme is smooth. Claude and
    /// the cat are always made of squares: they use "upscale".
    pub fn enlarge(&self, scale: usize) -> Image {
        if theme().is_smooth {
            smooth::enlarge(self, scale)
        } else {
            self.upscale(scale)
        }
    }

    /// The same for a photo, which has no shapes to follow.
    pub fn enlarge_photo(&self, scale: usize) -> Image {
        if theme().is_smooth {
            smooth::soften(self, scale)
        } else {
            self.upscale(scale)
        }
    }

    /// Soft in any theme.
    pub fn triangle(&mut self, x: i32, y: i32, (width, height): (i32, i32), is_left: bool, color: Pixel) {
        smooth::triangle(width, height, |i, j, opacity| {
            let i = if is_left { width - 1 - i } else { i };
            let at = (y + j) as usize * self.width + (x + i) as usize;
            self.pixels[at] = blend(self.pixels[at], color, opacity);
        });
    }

    /// Something long: a rectangle, with round ends if the theme is smooth.
    pub fn pill(&mut self, x: i32, y: i32, width: i32, height: i32, color: Pixel) {
        let radius = if theme().is_smooth { width.min(height) / 2 } else { 0 };
        self.rounded(x, y, width, height, radius, color);
    }

    /// Filled rectangle with round corners.
    pub fn rounded(&mut self, x: i32, y: i32, width: i32, height: i32, radius: i32, color: Pixel) {
        let radius = radius.min(width / 2).min(height / 2);
        if radius <= 0 {
            return self.rect(x, y, width, height, color);
        }
        self.rect(x, y + radius, width, height - 2 * radius, color);
        for (row, other) in (0..radius).map(|row| (y + row, y + height - 1 - row)) {
            self.rect(x + radius, row, width - 2 * radius, 1, color);
            self.rect(x + radius, other, width - 2 * radius, 1, color);
        }
        smooth::corner(radius, |i, j, opacity| {
            for y in [y + j, y + height - 1 - j] {
                for x in [x + i, x + width - 1 - i] {
                    self.mix(x, y, color, opacity);
                }
            }
        });
    }

    fn mix(&mut self, x: i32, y: i32, color: Pixel, opacity: u32) {
        if (0..self.width as i32).contains(&x) && (0..self.height as i32).contains(&y) {
            let pixel = &mut self.pixels[y as usize * self.width + x as usize];
            *pixel = match opacity {
                0 => *pixel,
                255 => color,
                _ if *pixel == CLEAR => color & 0x00ff_ffff | opacity << 24,
                _ => blend(*pixel, color, opacity),
            };
        }
    }

    /// Cuts its corners: this color is seen behind.
    pub fn round(&mut self, radius: usize, behind: Pixel) {
        let (width, height) = (self.width as i32, self.height as i32);
        smooth::corner(radius as i32, |i, j, opacity| {
            for (x, y) in [(i, j), (width - 1 - i, j), (i, height - 1 - j), (width - 1 - i, height - 1 - j)] {
                self.mix(x, y, behind, 255 - opacity);
            }
        });
    }

    /// An outline with the corners of the theme.
    pub fn outline(&mut self, x: i32, y: i32, width: i32, height: i32, thickness: i32, color: Pixel) {
        self.ring((x, y), (width, height), theme().corners as i32, thickness, color);
    }

    /// An outline with round corners.
    pub fn ring(
        &mut self,
        (x, y): (i32, i32),
        (width, height): (i32, i32),
        radius: i32,
        thickness: i32,
        color: Pixel,
    ) {
        let radius = radius.min(width / 2).min(height / 2);
        if radius <= 0 {
            return self.frame(x, y, width, height, thickness, color);
        }
        self.rect(x + radius, y, width - 2 * radius, thickness, color);
        self.rect(x + radius, y + height - thickness, width - 2 * radius, thickness, color);
        self.rect(x, y + radius, thickness, height - 2 * radius, color);
        self.rect(x + width - thickness, y + radius, thickness, height - 2 * radius, color);
        smooth::arc(radius, thickness, |i, j, opacity| {
            for y in [y + j, y + height - 1 - j] {
                for x in [x + i, x + width - 1 - i] {
                    self.mix(x, y, color, opacity);
                }
            }
        });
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
