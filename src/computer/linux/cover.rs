//! The cover of what is playing, reduced to the size of its tile.
use crate::receive::base64;
use crate::tiles::music::{COVER_HEIGHT, COVER_WIDTH, PHOTO_HEIGHT, PHOTO_WIDTH};
use crate::update::download;
use serde_json::{json, Value};
use std::ffi::OsString;
use std::fs::File;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{Cursor, Read};
use std::ops::Range;
use std::os::unix::ffi::OsStringExt;
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::sync::Arc;
use std::thread;
use zune_core::colorspace::ColorSpace;
use zune_core::options::DecoderOptions;
use zune_jpeg::JpegDecoder;

/// Nothing that is a cover is this big.
const MAX_BYTES: u64 = 20 << 20;
const MAX_SIDE: usize = 4096;

/// In both sizes. The first one says which photo is its own.
#[derive(Debug)]
pub struct Images {
    pub cover: Value,
    pub photo: Value,
}

impl PartialEq for Images {
    fn eq(&self, other: &Images) -> bool {
        self.cover == other.cover
    }
}

/// It is prepared in another thread, because it may have to be downloaded.
#[derive(Default)]
pub struct Cover {
    address: String,
    images: Option<Arc<Images>>,
    search: Option<Receiver<Option<Images>>>,
}

impl Cover {
    /// The one of this address, or None while it is not ready.
    pub fn follow(&mut self, address: &str) -> Option<Arc<Images>> {
        if self.address != address {
            *self = Cover { address: address.into(), ..Cover::default() };
            if !address.is_empty() {
                let (sender, receiver) = channel();
                let address = address.to_string();
                thread::spawn(move || sender.send(read(&address).and_then(|bytes| reduce(&bytes))));
                self.search = Some(receiver);
            }
        }
        match self.search.as_ref().map(Receiver::try_recv) {
            Some(Ok(images)) => (self.images, self.search) = (images.map(Arc::new), None),
            Some(Err(TryRecvError::Disconnected)) => self.search = None,
            _ => {}
        }
        self.images.clone()
    }
}

/// Browsers leave it in a file; Spotify gives its address on the Internet.
fn read(address: &str) -> Option<Vec<u8>> {
    if let Some(path) = address.strip_prefix("file://") {
        let path = decode_path(path);
        // opening something else, such as a pipe, could wait forever
        if !path.is_file() {
            return None;
        }
        let mut bytes = vec![];
        File::open(path).ok()?.take(MAX_BYTES).read_to_end(&mut bytes).ok()?;
        return Some(bytes);
    }
    if let Some(data) = address.strip_prefix("data:image/") {
        return base64::decode(data.split_once(";base64,")?.1);
    }
    address.starts_with("https://").then(|| download::bytes(address))?
}

/// "%20" is a space.
fn decode_path(path: &str) -> PathBuf {
    let mut bytes = vec![];
    let mut rest = path.as_bytes();
    while let Some((&first, others)) = rest.split_first() {
        let code = others.get(..2).filter(|_| first == b'%').and_then(|code| std::str::from_utf8(code).ok());
        let byte = code.and_then(|code| u8::from_str_radix(code, 16).ok());
        bytes.push(byte.unwrap_or(first));
        rest = if byte.is_some() { &others[2..] } else { others };
    }
    OsString::from_vec(bytes).into()
}

/// An image as it comes out of its file: so many bytes for each pixel.
struct Picture {
    width: usize,
    height: usize,
    channels: usize,
    bytes: Vec<u8>,
}

impl Picture {
    fn decode(bytes: &[u8]) -> Option<Picture> {
        let picture = if bytes.starts_with(b"\x89PNG") { decode_png(bytes) } else { decode_jpeg(bytes) }?;
        let size = picture.width * picture.height * picture.channels;
        (size > 0 && picture.bytes.len() >= size).then_some(picture)
    }

    /// Red, green and blue; the gray images only have one of them.
    fn color(&self, x: usize, y: usize) -> [u8; 3] {
        let pixel = &self.bytes[(y * self.width + x) * self.channels..][..self.channels];
        if self.channels < 3 {
            [pixel[0]; 3]
        } else {
            [pixel[0], pixel[1], pixel[2]]
        }
    }

    /// The average color of a rectangle.
    fn average(&self, columns: Range<usize>, rows: Range<usize>) -> [u8; 3] {
        let count = (columns.len() * rows.len()) as u32;
        let mut sum = [0u32; 3];
        for (x, y) in rows.flat_map(|y| columns.clone().map(move |x| (x, y))) {
            for (sum, value) in sum.iter_mut().zip(self.color(x, y)) {
                *sum += u32::from(value);
            }
        }
        sum.map(|sum| (sum / count) as u8)
    }
}

fn decode_png(bytes: &[u8]) -> Option<Picture> {
    let mut decoder = png::Decoder::new(Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().ok()?;
    if reader.info().width.max(reader.info().height) as usize > MAX_SIDE {
        return None;
    }
    let mut bytes = vec![0; reader.output_buffer_size()?];
    let frame = reader.next_frame(&mut bytes).ok()?;
    let channels = frame.color_type.samples();
    Some(Picture { width: frame.width as usize, height: frame.height as usize, channels, bytes })
}

fn decode_jpeg(bytes: &[u8]) -> Option<Picture> {
    let options = DecoderOptions::default()
        .set_max_width(MAX_SIDE)
        .set_max_height(MAX_SIDE)
        .jpeg_set_out_colorspace(ColorSpace::RGB);
    let mut decoder = JpegDecoder::new_with_options(Cursor::new(bytes), options);
    let bytes = decoder.decode().ok()?;
    let (width, height) = decoder.dimensions()?;
    Some(Picture { width, height, channels: decoder.output_colorspace()?.num_components(), bytes })
}

fn reduce(bytes: &[u8]) -> Option<Images> {
    let picture = Picture::decode(bytes)?;
    let mut hasher = DefaultHasher::new();
    bytes.hash(&mut hasher);
    let id = hasher.finish();
    let mut cover = resize(&picture, COVER_WIDTH, COVER_HEIGHT);
    cover["photo"] = id.into();
    let mut photo = resize(&picture, PHOTO_WIDTH, PHOTO_HEIGHT);
    photo["id"] = id.into();
    Some(Images { cover, photo: json!({ "photo": photo }) })
}

/// Cut on both sides so that it is not deformed. Blue, green and red of each pixel.
fn resize(picture: &Picture, new_width: usize, new_height: usize) -> Value {
    let (width, height) = (picture.width as f64, picture.height as f64);
    let scale = (width / new_width as f64).min(height / new_height as f64);
    // the pixels of the picture that a pixel of the cover takes, at least one
    let range = |i: usize, new: usize, old: usize| {
        let start = (old as f64 - new as f64 * scale) / 2.0;
        let first = ((start + i as f64 * scale) as usize).min(old - 1);
        first..((start + (i + 1) as f64 * scale) as usize).clamp(first + 1, old)
    };
    let mut colors = Vec::with_capacity(new_width * new_height * 3);
    for y in 0..new_height {
        for x in 0..new_width {
            let (columns, rows) = (range(x, new_width, picture.width), range(y, new_height, picture.height));
            let [red, green, blue] = picture.average(columns, rows);
            colors.extend([blue, green, red]);
        }
    }
    json!({"w": new_width, "h": new_height, "px": base64::encode(&colors)})
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graphics::Image;

    #[test]
    fn a_cover_is_reduced() {
        let red = Image::new(300, 200, crate::graphics::rgb(0xff0000));
        let images = reduce(&red.png()).unwrap();
        let cover = &images.cover;
        assert_eq!(cover["photo"], images.photo["photo"]["id"]);
        // the whole line has to fit in what a device accepts
        assert!(images.photo.to_string().len() < 150_000);
        let colors = base64::decode(cover["px"].as_str().unwrap()).unwrap();
        assert_eq!(colors.len(), COVER_WIDTH * COVER_HEIGHT * 3);
        assert!(colors.chunks(3).all(|color| color == [0, 0, 255]));
        assert!(reduce(b"not an image").is_none());
    }

    #[test]
    fn only_the_middle_of_a_wide_image() {
        let mut picture = Image::new(400, 63, crate::graphics::rgb(0x0000ff));
        picture.rect(171, 0, 58, 63, crate::graphics::rgb(0x00ff00));
        let colors = base64::decode(reduce(&picture.png()).unwrap().cover["px"].as_str().unwrap()).unwrap();
        assert!(colors.chunks(3).all(|color| color == [0, 255, 0]));
        assert!(reduce(&Image::new(1, 1, 0).png()).is_some());
    }

    #[test]
    fn addresses() {
        assert_eq!(decode_path("/tmp/a%20b%C3%B1%"), PathBuf::from("/tmp/a bñ%"));
        assert_eq!(read("data:image/png;base64,AAEC"), Some(vec![0, 1, 2]));
        assert_eq!(read("http://example.com/a.png"), None);
        assert_eq!(read("file:///dev/null"), None);
    }
}
