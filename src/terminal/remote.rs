//! The screen of this device: its service leaves a copy of the image in a file.
use super::{Frame, Size, Source};
use crate::device::pipes::{open_for_writing, TOUCHES};
use crate::graphics::{Grid, Pixel};
use crate::input::Input;
use crate::PUBLIC;
use std::fs::{self, File};
use std::io::Write;
use std::os::unix::fs::{FileExt, MetadataExt};
use std::path::Path;

pub struct Remote {
    grid: Option<Grid>,
    /// The open image and its number, to notice when the service starts again.
    image: Option<(File, u64)>,
    touches: Option<File>,
}

impl Remote {
    /// None if there is no service.
    pub fn open() -> Option<Remote> {
        let is_running = Path::new(PUBLIC).join("size").exists();
        is_running.then(|| Remote { grid: None, image: None, touches: open_for_writing(TOUCHES) })
    }
}

impl Source for Remote {
    fn frame(&mut self, _: Size, _: Size) -> Option<Frame> {
        let text = fs::read_to_string(format!("{PUBLIC}/size")).ok()?;
        let (width, height) = text.trim().split_once(' ')?;
        let grid = Grid::new(width.parse().ok()?, height.parse().ok()?);
        self.grid = Some(grid);
        Some(Frame::new(&grid))
    }

    fn load(&mut self) -> Option<(Vec<Pixel>, bool)> {
        let path = format!("{PUBLIC}/canvas");
        let grid = self.grid?;
        let metadata = fs::metadata(&path).ok()?;
        if metadata.len() != (grid.width * grid.height * size_of::<Pixel>()) as u64 {
            return None;
        }
        let is_new = self.image.as_ref().map(|image| image.1) != Some(metadata.ino());
        if is_new {
            self.image = Some((File::open(&path).ok()?, metadata.ino()));
            self.touches = open_for_writing(TOUCHES);
        }
        let mut bytes = vec![0; metadata.len() as usize];
        self.image.as_ref()?.0.read_exact_at(&mut bytes, 0).ok()?;
        let pixels = bytes.as_chunks().0.iter().map(|&pixel| Pixel::from_le_bytes(pixel)).collect();
        Some((pixels, is_new))
    }

    fn input(&mut self, input: Input) {
        if let (Some(touches), Some(line)) = (&mut self.touches, input.to_line()) {
            let _ = touches.write_all(line.as_bytes());
        }
    }
}
