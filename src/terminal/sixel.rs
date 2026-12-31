//! Shows an image with true pixels, in the sixel format.
//!
//! The image is split into blocks that start on whole cells, and only the ones that change are
//! sent. A gap is left at the top so that the fat pixels of the music tile, which are 6 pixels
//! tall, line up with the bands of the format, which are too.
use super::{free_rows, Frame, Size};
use crate::graphics::{are_same, Pixel, BLACK};
use std::collections::{HashMap, HashSet};
use std::fmt::Write;
use std::hash::{BuildHasherDefault, Hasher};

const BAND: usize = 6;
/// An image can have 256 colors.
const MAX_COLORS: usize = 250;
/// Of those, the ones that stay as they are when there are too many.
const EXACT_COLORS: usize = 64;

/// From one pixel to another, without the last one.
type Range = (usize, usize);

/// The usual one is made for data that cannot be trusted, and here it would take most of the time.
#[derive(Default)]
struct ColorHasher(u64);

impl Hasher for ColorHasher {
    fn write(&mut self, bytes: &[u8]) {
        bytes.iter().for_each(|&byte| self.write_u32(byte.into()));
    }

    fn write_u32(&mut self, color: u32) {
        let mixed = (self.0 ^ u64::from(color)).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        self.0 = mixed ^ mixed >> 32;
    }

    fn finish(&self) -> u64 {
        self.0
    }
}

type ColorMap<T> = HashMap<Pixel, T, BuildHasherDefault<ColorHasher>>;
type ColorSet = HashSet<Pixel, BuildHasherDefault<ColorHasher>>;

pub struct PixelView {
    pub frame: Frame,
    /// Pixels of a cell of the terminal.
    cell: Size,
    /// The gap at the top.
    lift: usize,
    block_height: usize,
    columns: Vec<Range>,
    /// What is already in the terminal; empty if nothing is.
    shown: Vec<Pixel>,
    /// How many bits of color each block loses, to have few enough.
    lost_bits: HashMap<(usize, usize), u32>,
}

impl PixelView {
    pub fn new(frame: Frame, cell: Size) -> PixelView {
        let (cell_width, cell_height) = cell;
        let block_height = (1..).map(|n| n * cell_height).find(|height| height % BAND == 0).unwrap();
        let mut edges = vec![0];
        edges.extend(frame.edges.iter().map(|x| x / cell_width * cell_width));
        edges.dedup();
        edges.push(frame.width);
        PixelView {
            lift: (BAND - frame.top % BAND) % BAND,
            frame,
            cell,
            block_height,
            columns: edges.windows(2).map(|edge| (edge[0], edge[1])).collect(),
            shown: vec![],
            lost_bits: HashMap::new(),
        }
    }

    fn height(&self) -> usize {
        self.frame.height + self.lift
    }

    pub fn fits(&self, (columns, rows): Size) -> bool {
        columns * self.cell.0 >= self.frame.width
            && rows.saturating_sub(free_rows()) * self.cell.1 >= self.height()
    }

    /// Everything will be sent again.
    pub fn forget(&mut self) {
        self.shown.clear();
        self.lost_bits.clear();
    }

    /// Cell of the terminal where the image starts, from 0, to be in the middle.
    fn origin(&self, (columns, rows): Size) -> Size {
        let width = self.frame.width.div_ceil(self.cell.0);
        let height = self.height().div_ceil(self.cell.1);
        ((columns - width) / 2, (rows - free_rows() - height) / 2)
    }

    /// Pixel of the image in the middle of a cell; the cells count from 1.
    pub fn pixel_at(&self, (column, row): (i32, i32), terminal: Size) -> (i32, i32) {
        let (left, top) = self.origin(terminal);
        let (width, height) = (self.cell.0 as i32, self.cell.1 as i32);
        let x = (column - 1 - left as i32) * width + width / 2;
        let y = (row - 1 - top as i32) * height + height / 2 - self.lift as i32;
        (x, y)
    }

    /// What must be written for the terminal to show this image.
    pub fn update(&mut self, image: Vec<Pixel>, terminal: Size) -> String {
        let (left, top) = self.origin(terminal);
        let mut output = String::new();
        for block_row in 0..self.height().div_ceil(self.block_height) {
            let start = block_row * self.block_height;
            let end = (start + self.block_height).min(self.height().next_multiple_of(BAND));
            let rows = (start, end);
            let changed: Vec<bool> =
                self.columns.iter().map(|&columns| self.has_changed(&image, columns, rows)).collect();
            // the blocks that go together are sent as one image
            let mut first = 0;
            for group in changed.chunk_by(|a, b| a == b) {
                let last = first + group.len() - 1;
                if group[0] {
                    let columns = (self.columns[first].0, self.columns[last].1);
                    let (x, y) = (left + columns.0 / self.cell.0, top + start / self.cell.1);
                    let _ = write!(output, "\x1b[{};{}H", y + 1, x + 1);
                    self.encode(&image, columns, rows, (first, block_row), &mut output);
                }
                first = last + 1;
            }
        }
        self.shown = image;
        output
    }

    fn has_changed(&self, image: &[Pixel], columns: Range, (start, end): Range) -> bool {
        self.shown.is_empty()
            || (start..end).any(|y| {
                let rows = self.row(image, y, columns).zip(self.row(&self.shown, y, columns));
                rows.is_some_and(|(new, shown)| !are_same(new, shown))
            })
    }

    /// Part of a row, counting the gap at the top; None if it is outside of the image.
    fn row<'a>(&self, image: &'a [Pixel], y: usize, (start, end): Range) -> Option<&'a [Pixel]> {
        let y = y.checked_sub(self.lift).filter(|&y| y < self.frame.height)?;
        Some(&image[y * self.frame.width + start..y * self.frame.width + end])
    }

    fn encode(
        &mut self,
        image: &[Pixel],
        columns: Range,
        (start, end): Range,
        block: (usize, usize),
        output: &mut String,
    ) {
        let width = columns.1 - columns.0;
        let blank = vec![image.first().copied().unwrap_or(BLACK); width];
        let rows: Vec<&[Pixel]> =
            (start..end).map(|y| self.row(image, y, columns).unwrap_or(&blank)).collect();
        let lost_bits = self.lost_bits.entry(block).or_insert(0);
        let mut picture = Picture::new(&rows, *lost_bits);
        while picture.colors.len() > MAX_COLORS {
            *lost_bits += 1;
            picture = Picture::new(&rows, *lost_bits);
        }

        let _ = write!(output, "\x1bP0;1;0q\"1;1;{width};{}", end - start);
        write_colors(&picture.colors, output);
        let mut writer = BandWriter::new(width, picture.colors.len());
        for band in picture.pixels.chunks(width * BAND) {
            writer.write(band, output);
        }
        output.push_str("\x1b\\");
    }
}

/// An image where each pixel is the number of its color. The drawings of the dock have fat pixels, so most of
/// the rows are the same as the one above: they are only read once.
struct Picture {
    colors: Vec<Pixel>,
    pixels: Vec<u16>,
}

impl Picture {
    /// Without the last bits of each color, similar ones become the same. Those that are seen the
    /// most stay as they are: the background of a tile has to be the same in all the blocks.
    fn new(rows: &[&[Pixel]], lost_bits: u32) -> Picture {
        let exact = if lost_bits > 0 { most_used(rows) } else { ColorSet::default() };
        let mut numbers = ColorMap::<u16>::default();
        let mut colors = vec![];
        let mut pixels = Vec::with_capacity(rows.iter().map(|row| row.len()).sum());
        for same_rows in rows.chunk_by(|a, b| are_same(a, b)) {
            let start = pixels.len();
            for run in same_rows[0].chunk_by(|a, b| a == b) {
                let is_exact = lost_bits == 0 || exact.contains(&run[0]);
                let color = if is_exact { run[0] } else { without_bits(run[0], lost_bits) };
                let number = *numbers.entry(color).or_insert_with(|| {
                    colors.push(color);
                    colors.len() as u16 - 1
                });
                pixels.extend(std::iter::repeat_n(number, run.len()));
            }
            let end = pixels.len();
            (1..same_rows.len()).for_each(|_| pixels.extend_from_within(start..end));
        }
        Picture { colors, pixels }
    }
}

fn most_used(rows: &[&[Pixel]]) -> ColorSet {
    let mut counts = ColorMap::<usize>::default();
    for same_rows in rows.chunk_by(|a, b| are_same(a, b)) {
        for run in same_rows[0].chunk_by(|a, b| a == b) {
            *counts.entry(run[0]).or_default() += run.len() * same_rows.len();
        }
    }
    let mut counts: Vec<_> = counts.into_iter().map(|(color, count)| (count, color)).collect();
    counts.sort_unstable_by(|a, b| b.cmp(a));
    counts.into_iter().take(EXACT_COLORS).map(|(_, color)| color).collect()
}

/// In the middle of the colors that become the same; black stays black.
fn without_bits(color: Pixel, lost_bits: u32) -> Pixel {
    let half_step = ((1 << lost_bits) - 1) / 2;
    let channel = |shift: u32| {
        let value = (color >> shift & 255) >> lost_bits << lost_bits;
        (if value > 0 { value + half_step } else { 0 }) << shift
    };
    channel(16) | channel(8) | channel(0)
}

/// The format wants them from 0 to 100.
fn write_colors(colors: &[Pixel], output: &mut String) {
    let percent = |color: Pixel, shift: u32| ((color >> shift & 255) as f64 * 100.0 / 255.0).round() as u32;
    for (number, &color) in colors.iter().enumerate() {
        let (red, green, blue) = (percent(color, 16), percent(color, 8), percent(color, 0));
        let _ = write!(output, "#{number};2;{red};{green};{blue}");
    }
}

/// Six rows, color by color: each letter says which of the six pixels of a column have it.
struct BandWriter {
    width: usize,
    /// For each color, those letters without their offset. Between bands they are all 0.
    masks: Vec<u8>,
    /// For each color, its first column and the one after its last one: empty if it is not used.
    spans: Vec<Range>,
    used: Vec<usize>,
}

impl BandWriter {
    fn new(width: usize, color_count: usize) -> BandWriter {
        let spans = vec![(width, 0); color_count];
        BandWriter { width, masks: vec![0; color_count * width], spans, used: vec![] }
    }

    fn write(&mut self, band: &[u16], output: &mut String) {
        self.read(band);
        for (i, color) in std::mem::take(&mut self.used).into_iter().enumerate() {
            if i > 0 {
                output.push('$'); // back to the start of the band
            }
            let _ = write!(output, "#{color}");
            let (first, end) = std::mem::replace(&mut self.spans[color], (self.width, 0));
            write_run(0, first, output);
            let row = &mut self.masks[color * self.width..][first..end];
            for run in row.chunk_by(|a, b| a == b) {
                write_run(run[0], run.len(), output);
            }
            row.fill(0);
        }
        output.push('-'); // next band
    }

    fn read(&mut self, band: &[u16]) {
        let rows: Vec<&[u16]> = band.chunks(self.width).collect();
        let mut y = 0;
        for same_rows in rows.chunk_by(|a, b| a == b) {
            let bits = ((1 << same_rows.len()) - 1) << y;
            y += same_rows.len();
            let mut start = 0;
            for run in same_rows[0].chunk_by(|a, b| a == b) {
                let (color, end) = (run[0] as usize, start + run.len());
                let span = &mut self.spans[color];
                if span.1 == 0 {
                    self.used.push(color);
                }
                *span = (span.0.min(start), span.1.max(end));
                for mask in &mut self.masks[color * self.width..][start..end] {
                    *mask |= bits;
                }
                start = end;
            }
        }
    }
}

/// The same letter several times.
fn write_run(mask: u8, length: usize, output: &mut String) {
    let letter = (b'?' + mask) as char;
    if length > 3 {
        let _ = write!(output, "!{length}{letter}");
    } else {
        output.extend(std::iter::repeat_n(letter, length));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graphics::{rgb, Grid};

    const WIDTH: usize = 400;
    const HEIGHT: usize = 211;
    const TERMINAL: Size = (40, 13);

    /// Draws sixel images on a screen as a terminal would.
    fn draw_on(screen: &mut [Pixel], output: &str) {
        for part in output.split("\x1b[").skip(1) {
            let (position, image) = part.split_once('H').unwrap();
            let (row, column) = position.split_once(';').unwrap();
            let left = (column.parse::<usize>().unwrap() - 1) * 10;
            let top = (row.parse::<usize>().unwrap() - 1) * 20;
            let image = image.split_once('q').unwrap().1.strip_suffix("\x1b\\").unwrap();
            draw_sixel(screen, image.as_bytes(), left, top);
        }
    }

    fn draw_sixel(screen: &mut [Pixel], image: &[u8], left: usize, top: usize) {
        let mut colors = HashMap::new();
        let (mut color, mut x, mut y) = (0, left, top);
        let mut rest = image;
        while let Some((&letter, after)) = rest.split_first() {
            rest = after;
            let mut repeat = 1;
            let mut mask = letter;
            match letter {
                b'"' => {
                    read_numbers(&mut rest);
                    continue;
                }
                b'#' => {
                    let numbers = read_numbers(&mut rest);
                    color = numbers[0];
                    if let [_, _, red, green, blue] = numbers[..] {
                        let value = |percent: usize| (percent * 255 / 100) as u32;
                        colors.insert(color, rgb(value(red) << 16 | value(green) << 8 | value(blue)));
                    }
                    continue;
                }
                b'$' => {
                    x = left;
                    continue;
                }
                b'-' => {
                    x = left;
                    y += BAND;
                    continue;
                }
                b'!' => {
                    repeat = read_numbers(&mut rest)[0];
                    mask = rest[0];
                    rest = &rest[1..];
                }
                _ => {}
            }
            for _ in 0..repeat {
                for row in (0..BAND).filter(|row| (mask - b'?') >> row & 1 == 1) {
                    screen[(y + row) * WIDTH + x] = colors[&color];
                }
                x += 1;
            }
        }
    }

    fn read_numbers(rest: &mut &[u8]) -> Vec<usize> {
        let is_number = |byte: &u8| byte.is_ascii_digit() || *byte == b';';
        let length = rest.iter().take_while(|byte| is_number(byte)).count();
        let (numbers, after) = rest.split_at(length);
        *rest = after;
        std::str::from_utf8(numbers).unwrap().split(';').map(|number| number.parse().unwrap()).collect()
    }

    #[test]
    fn the_terminal_shows_the_same_image() {
        let mut view = PixelView::new(Frame::new(&Grid::new(WIDTH, HEIGHT)), (10, 20));
        assert!(view.fits(TERMINAL));
        let mut screen = vec![0; WIDTH * WIDTH];
        let colors = [0, 0xffffff, 0xff0000, 0x00ff00].map(rgb);
        for step in [0, 3] {
            let image: Vec<Pixel> =
                (0..WIDTH * HEIGHT).map(|i| colors[((i + step) / 7 + i / WIDTH / 5) % 4]).collect();
            let output = view.update(image.clone(), TERMINAL);
            draw_on(&mut screen, &output);
            for y in 0..HEIGHT {
                assert!(screen[(y + view.lift) * WIDTH..][..WIDTH] == image[y * WIDTH..][..WIDTH], "row {y}");
            }
            assert_eq!(view.update(image, TERMINAL), "");
        }
    }

    /// A background is the same beside a photo as anywhere else.
    #[test]
    fn too_many_colors() {
        let ground = rgb(0x1b1c20);
        let photo: Vec<Pixel> = (0..6000).map(|i| if i % 2 == 0 { ground } else { rgb(i * 2741) }).collect();
        let mut bits = 0;
        let picture = loop {
            let picture = Picture::new(&[&photo], bits);
            if picture.colors.len() <= MAX_COLORS {
                break picture;
            }
            bits += 1;
        };
        assert!(bits > 0 && picture.colors[picture.pixels[0] as usize] == ground);
    }

    #[test]
    fn position_of_the_mouse() {
        let view = PixelView::new(Frame::new(&Grid::new(WIDTH, HEIGHT)), (10, 20));
        assert_eq!(view.pixel_at((1, 1), TERMINAL), (5, 10 - view.lift as i32));
        assert_eq!(view.pixel_at((3, 2), (44, 13)), (5, 30 - view.lift as i32));
    }
}
