//! The images of the tiles: PNG files of the person, which can have several frames, and icons.
use super::definition::Frames;
use super::icons;
use crate::graphics::{blend, icon as smooth_icon, rgb, theme, Image, Pixel, Scaler, CLEAR};
use crate::tiles::modified;
use std::collections::HashMap;
use std::io::{self, BufReader, ErrorKind};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::SystemTime;
use std::{ffi::OsStr, fs};

/// Before the name of an icon, instead of that of a file.
pub const ICON: &str = "icon ";
const MAX_BYTES: u64 = 8 << 20;
const MAX_SIDE: u32 = 4096;
const MAX_FRAMES: usize = 64;
/// With more than this, those that are not used now are forgotten.
const MAX_READY: usize = 80;
/// Around an icon.
const ICON_MARGIN: usize = 24;

/// Image, frames, width, height and color.
type Key = (String, Option<Frames>, usize, usize, Pixel);
/// When a file was changed, and what it has. None if it is not an image.
type File = (Option<SystemTime>, Option<Rc<Image>>);

pub struct Images {
    dir: PathBuf,
    files: HashMap<String, File>,
    /// With the size in which they are shown.
    ready: HashMap<Key, Rc<Vec<Image>>>,
}

impl Images {
    pub fn new(tiles: &Path) -> Images {
        Images { dir: tiles.join("images"), files: HashMap::new(), ready: HashMap::new() }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// The names of the files there are.
    pub fn names(&self) -> Vec<String> {
        let entries = fs::read_dir(&self.dir).into_iter().flatten().flatten();
        let names = entries.filter(|entry| is_png(&entry.path())).map(|entry| entry.file_name());
        let mut names: Vec<String> = names.filter_map(|name| name.into_string().ok()).collect();
        names.sort();
        names
    }

    /// Copies an image to the folder of the tiles. Returns its name there.
    pub fn import(&self, path: &Path) -> io::Result<String> {
        let not_an_image = || io::Error::from(ErrorKind::InvalidData);
        decode(path).ok_or_else(not_an_image)?;
        let stem = path.file_stem().and_then(OsStr::to_str).ok_or_else(not_an_image)?;
        fs::create_dir_all(&self.dir)?;
        let content = fs::read(path)?;
        let names = std::iter::once(format!("{stem}.png")).chain((2..).map(|i| format!("{stem}-{i}.png")));
        for name in names {
            let target = self.dir.join(&name);
            if !target.exists() {
                fs::write(target, content)?;
                return Ok(name);
            }
            if fs::read(target)? == content {
                return Ok(name);
            }
        }
        unreachable!("there is always another number")
    }

    /// Every frame, in the middle of a rectangle of this size. None if there is no such image.
    pub fn frames(
        &mut self,
        name: &str,
        frames: Option<Frames>,
        (width, height): (usize, usize),
        color: Pixel,
    ) -> Option<Rc<Vec<Image>>> {
        let key = (name.to_string(), frames, width, height, color);
        let icon = name.strip_prefix(ICON);
        let sheet = if icon.is_some() { None } else { Some(self.load(name)?) };
        if let Some(ready) = self.ready.get(&key) {
            return Some(ready.clone());
        }
        let new = match (icon, sheet) {
            (Some(icon), _) => {
                let space = (width.saturating_sub(2 * ICON_MARGIN), height.saturating_sub(2 * ICON_MARGIN));
                // the smooth ones already have some space around
                let side = space.0.min(space.1) + ICON_MARGIN;
                let drawn = icons::draw(icon, color)?;
                match smooth_icon(icon, side, color) {
                    Some(smooth) => vec![place(&smooth, (side, side), (width, height))],
                    None => vec![place(&drawn, space, (width, height))],
                }
            }
            (_, Some(sheet)) => {
                let pieces = split(&sheet, frames);
                pieces.iter().map(|frame| place(frame, (width, height), (width, height))).collect()
            }
            _ => return None,
        };
        if self.ready.len() >= MAX_READY {
            self.ready.clear();
        }
        let new = Rc::new(new);
        self.ready.insert(key, new.clone());
        Some(new)
    }

    /// Reads a file, only if it changed.
    fn load(&mut self, name: &str) -> Option<Rc<Image>> {
        let path = self.dir.join(name);
        let stamp = modified(&path);
        if self.files.get(name).is_none_or(|(before, _)| *before != stamp) {
            self.ready.retain(|key, _| key.0 != name);
            self.files.insert(name.into(), (stamp, decode(&path).map(Rc::new)));
        }
        self.files.get(name)?.1.clone()
    }
}

fn is_png(path: &Path) -> bool {
    path.extension().is_some_and(|extension| extension.eq_ignore_ascii_case("png"))
}

/// Over the color of the tiles, if it is transparent.
fn decode(path: &Path) -> Option<Image> {
    // opening something else, such as a pipe, could wait forever
    let metadata = fs::metadata(path).ok()?;
    if !metadata.is_file() || metadata.len() > MAX_BYTES {
        return None;
    }
    let mut decoder = png::Decoder::new(BufReader::new(fs::File::open(path).ok()?));
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().ok()?;
    if reader.info().width.max(reader.info().height) > MAX_SIDE {
        return None;
    }
    let mut bytes = vec![0; reader.output_buffer_size()?];
    let frame = reader.next_frame(&mut bytes).ok()?;
    let channels = frame.color_type.samples();
    let pixels = bytes[..frame.buffer_size()].chunks_exact(channels).map(|pixel| match *pixel {
        [gray] => mix([gray; 3], 255),
        [gray, alpha] => mix([gray; 3], alpha),
        [red, green, blue] => mix([red, green, blue], 255),
        [red, green, blue, alpha] => mix([red, green, blue], alpha),
        _ => CLEAR,
    });
    Some(Image { width: frame.width as usize, height: frame.height as usize, pixels: pixels.collect() })
}

fn mix([red, green, blue]: [u8; 3], alpha: u8) -> Pixel {
    blend(theme().background, rgb(u32::from_be_bytes([0, red, green, blue])), alpha.into())
}

/// The frames of a sheet, by rows. If nobody said how many, a strip of squares has as many as fit.
fn split(sheet: &Image, frames: Option<Frames>) -> Vec<Image> {
    let is_strip = sheet.width >= 2 * sheet.height && sheet.width.is_multiple_of(sheet.height);
    let automatic = if is_strip { (sheet.width / sheet.height, 1) } else { (1, 1) };
    let (columns, rows) = frames.unwrap_or(automatic);
    let (columns, rows) = (columns.clamp(1, sheet.width), rows.clamp(1, sheet.height));
    let (width, height) = (sheet.width / columns, sheet.height / rows);
    let corners = (0..rows).flat_map(|row| (0..columns).map(move |column| (column * width, row * height)));
    let cut = |(x, y): (usize, usize)| {
        let pixels = (y..y + height).flat_map(|y| sheet.row(y)[x..x + width].iter().copied());
        Image { width, height, pixels: pixels.collect() }
    };
    corners.take(MAX_FRAMES).map(cut).collect()
}

/// As big as it fits in the space. Small drawings grow a whole number of times, to stay sharp.
fn place(image: &Image, space: (usize, usize), (width, height): (usize, usize)) -> Image {
    let whole = (space.0 / image.width).min(space.1 / image.height);
    let scaled = if whole >= 2 {
        image.upscale(whole)
    } else {
        let scaler = Scaler::new((image.width, image.height), (space.0.max(1), space.1.max(1)));
        let mut scaled = Image::new(scaler.to.0, scaler.to.1, CLEAR);
        scaler.update(&image.pixels, 0..image.width, 0..image.height, &mut scaled.pixels);
        scaled
    };
    let mut result = Image::new(width, height, theme().background);
    let left = width.saturating_sub(scaled.width) / 2;
    result.paste(&scaled, left, height.saturating_sub(scaled.height) / 2);
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graphics::{GREEN, RED, WHITE};

    #[test]
    fn sheets() {
        let mut sheet = Image::new(32, 16, RED);
        sheet.rect(16, 0, 16, 16, GREEN);
        let frames = split(&sheet, None);
        assert!(frames.len() == 2 && frames[0].pixels[0] == RED && frames[1].pixels[0] == GREEN);
        assert_eq!(split(&sheet, Some((4, 2))).len(), 8);
        assert_eq!(split(&sheet, Some((1, 1))).len(), 1);
        assert_eq!(split(&Image::new(30, 16, RED), None).len(), 1);
        assert_eq!(split(&Image::new(1, 1, RED), Some((9, 9))).len(), 1);
    }

    #[test]
    fn files() {
        let dir = std::env::temp_dir().join(format!("jogakbo-images-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let mut images = Images::new(&dir);
        let one = dir.join("one.png");
        fs::write(&one, Image::new(16, 16, RED).png()).unwrap();
        assert_eq!(images.import(&one).unwrap(), "one.png");
        assert_eq!(images.import(&one).unwrap(), "one.png"); // the same one
        fs::write(&one, Image::new(8, 8, WHITE).png()).unwrap();
        assert_eq!(images.import(&one).unwrap(), "one-2.png");
        assert_eq!(images.names(), ["one-2.png", "one.png"]);

        let frames = images.frames("one.png", None, (168, 162), WHITE).unwrap();
        assert_eq!((frames[0].width, frames[0].height), (168, 162));
        assert_eq!((frames[0].row(80)[84], frames[0].row(0)[0]), (RED, theme().background)); // ten times
        assert!(images.frames("icon star", None, (168, 162), GREEN).unwrap()[0].pixels.contains(&GREEN));

        fs::write(&one, "not an image").unwrap();
        assert!(images.import(&one).is_err() && images.import(&dir).is_err());
        for missing in ["none.png", "icon none"] {
            assert!(images.frames(missing, None, (10, 10), WHITE).is_none());
        }
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn transparency() {
        assert_eq!((mix([255, 0, 0], 0), mix([9, 8, 7], 255)), (theme().background, rgb(0x090807)));
    }
}
