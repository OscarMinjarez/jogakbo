//! Draws directly on the screen, through its file (/dev/fb0).
use crate::config::Config;
use crate::graphics::{Image, Mode, Pixel};
use crate::lang::{fill, tr};
use std::fs::{self, File, OpenOptions};
use std::os::{fd::AsRawFd, unix::fs::FileExt};
use std::{io, path::Path};

const FBIOGET_VSCREENINFO: u32 = 0x4600;
/// Touches come as fractions of the glass: from 0 to this.
pub const GLASS_SIZE: i64 = 65536;

pub struct Framebuffer {
    file: File,
    mode: Mode,
    /// As in the console of Linux: 0 normal, 1 right, 2 upside down, 3 left.
    rotation: usize,
    /// Screen pixels of each pixel of the dock.
    scale: usize,
    /// Size of the dock.
    pub width: usize,
    pub height: usize,
    /// Where it starts on the screen, to be in the middle.
    left: usize,
    top: usize,
    pub description: String,
}

/// Part of an image, in pixels.
#[derive(Clone, Copy)]
struct Area {
    x: usize,
    y: usize,
    width: usize,
    height: usize,
}

impl Framebuffer {
    /// Opens the configured screen and finds out what it is like.
    pub fn open(config: &Config) -> Result<Framebuffer, String> {
        let path = config.get("screen").filter(|&path| path != "auto").unwrap_or("/dev/fb0");
        let error = |e: io::Error| fill("Cannot use {}: {}", &[&path, &e]);
        let file = OpenOptions::new().read(true).write(true).open(path).map_err(error)?;
        let info = read_info(&file).map_err(error)?;
        let real_path = fs::canonicalize(path).map_err(error)?;
        let name = real_path.file_name().unwrap_or_default().to_string_lossy();
        let row_bytes = read_number(format!("/sys/class/graphics/{name}/stride"))
            .ok_or(tr("Unknown row length of the screen"))?;
        let mode = mode_from_info(&info, row_bytes);

        // unless configured, the rotation of the text console
        let console_rotation = || read_number("/sys/class/graphics/fbcon/rotate");
        let rotation = config.number("rotation", 0, 3).or_else(console_rotation).unwrap_or(0) % 4;
        // with a chosen number of tiles, the image already comes with the size of the screen
        let automatic = || config.number("scale", 1, 8).unwrap_or_else(|| mode.automatic_scale());
        let scale = if config.grid().is_some() { 1 } else { automatic() };
        let size = match mode.millimeters {
            0 => tr("unknown physical size").to_string(),
            millimeters => fill("{} mm wide", &[&millimeters]),
        };
        let description = fill(
            "{}: {}x{}, {} bits, {}, rotation {}, scale {}",
            &[&path, &mode.width, &mode.height, &mode.bits, &size, &rotation, &scale],
        );
        let mut screen = Framebuffer::new(file, mode, rotation, scale)?;
        screen.description = description;
        Ok(screen)
    }

    fn new(file: File, mode: Mode, rotation: usize, scale: usize) -> Result<Framebuffer, String> {
        let is_supported =
            |&(position, bits): &(u32, u32)| (1..=8).contains(&bits) && position + bits <= mode.bits as u32;
        if !(2..=4).contains(&mode.bits.div_ceil(8)) || !mode.channels.iter().all(is_supported) {
            let channels = format!("{:?}", mode.channels);
            return Err(fill("Unsupported color format: {} bits {}", &[&mode.bits, &channels]));
        }
        // the size as it is on the screen, and as it is seen
        let (across, down) = (mode.width / scale, mode.height / scale);
        let (width, height) = if rotation % 2 == 1 { (down, across) } else { (across, down) };
        let left = mode.offset_x + (mode.width - across * scale) / 2;
        let top = mode.offset_y + (mode.height - down * scale) / 2;
        Ok(Framebuffer { file, mode, rotation, scale, width, height, left, top, description: String::new() })
    }

    /// Point of the dock under a point of the glass. It can be outside.
    pub fn point(&self, x: i64, y: i64) -> (i32, i32) {
        let convert = |position: i64, size: usize, start: usize| {
            let pixel = position * size as i64 / GLASS_SIZE - start as i64;
            pixel.div_euclid(self.scale as i64) as i32
        };
        let across = convert(x, self.mode.width, self.left - self.mode.offset_x);
        let down = convert(y, self.mode.height, self.top - self.mode.offset_y);
        let (last_x, last_y) = (self.width as i32 - 1, self.height as i32 - 1);
        match self.rotation {
            0 => (across, down),
            1 => (down, last_y - across),
            2 => (last_x - across, last_y - down),
            _ => (last_x - down, across),
        }
    }

    /// Sends a rectangle of the image to the screen.
    pub fn draw(&self, image: &Image, x: usize, y: usize, width: usize, height: usize) -> io::Result<()> {
        let area = Area { x, y, width, height };
        let target = self.on_screen(area);
        let pixel_bytes = self.mode.bits.div_ceil(8);
        let mut line = vec![0u8; target.width * self.scale * pixel_bytes];
        for row in 0..target.height {
            let (start, step) = self.walk(image.width, area, row);
            for (i, block) in line.chunks_exact_mut(self.scale * pixel_bytes).enumerate() {
                let pixel = image.pixels[start.wrapping_add_signed(step * i as isize)];
                let color = self.color(pixel);
                for bytes in block.chunks_exact_mut(pixel_bytes) {
                    bytes.copy_from_slice(&color[..pixel_bytes]);
                }
            }
            for repeat in 0..self.scale {
                let y = self.top + (target.y + row) * self.scale + repeat;
                let x = self.left + target.x * self.scale;
                self.file.write_all_at(&line, (y * self.mode.row_bytes + x * pixel_bytes) as u64)?;
            }
        }
        Ok(())
    }

    /// Where an area of the image falls on the screen, before enlarging it.
    fn on_screen(&self, Area { x, y, width, height }: Area) -> Area {
        match self.rotation {
            0 => Area { x, y, width, height },
            1 => Area { x: self.height - y - height, y: x, width: height, height: width },
            2 => Area { x: self.width - x - width, y: self.height - y - height, width, height },
            _ => Area { x: y, y: self.width - x - width, width: height, height: width },
        }
    }

    /// For a row of the screen: its first pixel in the image, and how far the next one is.
    fn walk(&self, image_width: usize, Area { x, y, width, height }: Area, row: usize) -> (usize, isize) {
        match self.rotation {
            0 => ((y + row) * image_width + x, 1),
            1 => ((y + height - 1) * image_width + x + row, -(image_width as isize)),
            2 => ((y + height - 1 - row) * image_width + x + width - 1, -1),
            _ => (y * image_width + x + width - 1 - row, image_width as isize),
        }
    }

    /// The color as the screen wants it.
    fn color(&self, pixel: Pixel) -> [u8; 4] {
        let mut color = 0;
        for (shift, (position, bits)) in [16, 8, 0].into_iter().zip(self.mode.channels) {
            color |= ((pixel >> shift & 255) >> (8 - bits)) << position;
        }
        color.to_le_bytes()
    }
}

/// fb_var_screeninfo.
fn read_info(file: &File) -> io::Result<[u32; 40]> {
    let mut info = [0u32; 40];
    match unsafe { libc::ioctl(file.as_raw_fd(), FBIOGET_VSCREENINFO as _, info.as_mut_ptr()) } {
        0 => Ok(info),
        _ => Err(io::Error::last_os_error()),
    }
}

fn mode_from_info(info: &[u32; 40], row_bytes: usize) -> Mode {
    let field = |i: usize| info[i] as usize;
    Mode {
        width: field(0),
        height: field(1),
        offset_x: field(4),
        offset_y: field(5),
        bits: field(6),
        channels: [(info[8], info[9]), (info[11], info[12]), (info[14], info[15])],
        millimeters: if (21..5000).contains(&info[23]) { field(23) } else { 0 }, // many screens lie
        row_bytes,
    }
}

fn read_number(path: impl AsRef<Path>) -> Option<usize> {
    fs::read_to_string(path).ok()?.trim().parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graphics::rgb;

    /// Rows outside of the visible part, above and below, and bytes after each row.
    const HIDDEN_ROWS: usize = 2;
    const SPARE_BYTES: usize = 12;

    fn mode(width: usize, height: usize, bits: usize, channels: [(u32, u32); 3]) -> Mode {
        let row_bytes = width * bits / 8 + SPARE_BYTES;
        Mode { width, height, millimeters: 0, row_bytes, bits, channels, offset_x: 0, offset_y: HIDDEN_ROWS }
    }

    fn test_image(width: usize, height: usize) -> Image {
        let mut image = Image::new(width, height, 0);
        for (i, pixel) in image.pixels.iter_mut().enumerate() {
            *pixel = rgb((i as u32).wrapping_mul(2654435761) >> 8);
        }
        image
    }

    /// Every point of the screen must be the matching one of the image, what is touched must be
    /// what is seen there, and nothing may spill over.
    fn check(mode: Mode, rotation: usize, scale: usize) {
        let name = format!("jogakbo-{}-{}-{rotation}-{scale}", std::process::id(), mode.width);
        let path = std::env::temp_dir().join(name);
        let file = OpenOptions::new().read(true).write(true).create(true).truncate(true).open(&path).unwrap();
        fs::remove_file(&path).unwrap();
        let rows = mode.height + 2 * HIDDEN_ROWS;
        file.set_len((mode.row_bytes * rows) as u64).unwrap();
        let screen = Framebuffer::new(file.try_clone().unwrap(), mode.clone(), rotation, scale).unwrap();

        let mut image = test_image(screen.width, screen.height);
        screen.draw(&image, 0, 0, screen.width, screen.height).unwrap();
        image.rect(3, 2, 6, 5, rgb(0x123456));
        screen.draw(&image, 3, 2, 6, 5).unwrap(); // only a tile

        let mut data = vec![0; mode.row_bytes * rows];
        assert_eq!(file.metadata().unwrap().len(), data.len() as u64);
        file.read_exact_at(&mut data, 0).unwrap();
        let pixel_bytes = mode.bits / 8;
        for y in 0..rows {
            for x in 0..mode.row_bytes / pixel_bytes {
                let start = y * mode.row_bytes + x * pixel_bytes;
                let middle = |position: usize, size: usize| {
                    ((position as i64 * 2 + 1) * GLASS_SIZE).div_euclid(size as i64 * 2)
                };
                let is_visible = x < mode.width && (HIDDEN_ROWS..HIDDEN_ROWS + mode.height).contains(&y);
                let color = is_visible.then(|| {
                    let (across, down) = (middle(x, mode.width), middle(y - HIDDEN_ROWS, mode.height));
                    let (image_x, image_y) = screen.point(across, down);
                    let column = usize::try_from(image_x).ok().filter(|&x| x < image.width)?;
                    let row = usize::try_from(image_y).ok().filter(|&y| y < image.height)?;
                    Some(screen.color(image.row(row)[column]))
                });
                let expected = color.flatten().unwrap_or([0; 4]);
                assert_eq!(
                    data[start..start + pixel_bytes],
                    expected[..pixel_bytes],
                    "{rotation} {scale} {x},{y}"
                );
            }
        }
    }

    #[test]
    fn rotations_scales_and_colors() {
        const RGB: [(u32, u32); 3] = [(16, 8), (8, 8), (0, 8)];
        const BGR: [(u32, u32); 3] = [(0, 8), (8, 8), (16, 8)];
        const RGB565: [(u32, u32); 3] = [(11, 5), (5, 6), (0, 5)];
        const HIGH: [(u32, u32); 3] = [(20, 8), (10, 8), (0, 8)];
        for rotation in 0..4 {
            for scale in 1..4 {
                check(mode(97, 61, 32, RGB), rotation, scale);
                check(mode(80, 128, 32, BGR), rotation, scale);
                check(mode(64, 41, 16, RGB565), rotation, scale);
                check(mode(50, 33, 24, RGB), rotation, scale);
                check(mode(40, 30, 32, HIGH), rotation, scale);
            }
        }
    }

    /// The four corners as they are seen, starting at the top left and clockwise.
    #[test]
    fn corners() {
        let corners = [(0, 0), (GLASS_SIZE - 1, 0), (GLASS_SIZE - 1, GLASS_SIZE - 1), (0, GLASS_SIZE - 1)];
        for rotation in 0..4 {
            let file = File::open("/dev/null").unwrap();
            let screen = Framebuffer::new(file, Mode::simulated(80, 128, 0), rotation, 1).unwrap();
            let (right, bottom) = (screen.width as i32 - 1, screen.height as i32 - 1);
            let seen = [(0, 0), (right, 0), (right, bottom), (0, bottom)];
            for (i, corner) in seen.into_iter().enumerate() {
                let (x, y) = corners[(i + 4 - rotation) % 4];
                let (x, y) = if rotation % 2 == 1 { corners[(i + rotation) % 4] } else { (x, y) };
                assert_eq!(screen.point(x, y), corner, "rotation {rotation}, corner {i}");
            }
        }
    }
}
