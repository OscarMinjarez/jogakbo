//! The dock in a terminal: the one of this computer, or a copy of the screen of a device.
//! With true pixels if the terminal supports images (sixel) and is big enough; otherwise, a
//! smaller version with colored blocks.
mod blocks;
mod capabilities;
#[cfg(target_os = "linux")]
mod remote;
mod sixel;

use crate::computer::{run_dir, Local};
use crate::graphics::{Grid, Pixel, Scaler, BLACK, GAP};
use crate::input::{Input, Parser};
use crate::platform::{read_keys, terminal_size, write_out, Terminal, RENEW};
use crate::tiles::seconds;
use blocks::BlockView;
use sixel::PixelView;
use std::time::{Duration, Instant, SystemTime};

pub const STEP: Duration = Duration::from_millis(200);
/// Time to read the keys, even if drawing took too long.
const LEAST_WAIT: Duration = Duration::from_millis(20);
/// What is drawn while the window is still changing may get lost: this later, it is repeated.
const SETTLE: Duration = Duration::from_secs(1);

/// Columns and rows, or width and height.
pub type Size = (usize, usize);

/// The size of the image and where it can be split.
#[derive(Clone, PartialEq, Debug)]
pub struct Frame {
    pub width: usize,
    pub height: usize,
    /// Where the tiles start.
    top: usize,
    /// In the middle of the space between tiles.
    edges: Vec<usize>,
}

impl Frame {
    pub fn new(grid: &Grid) -> Frame {
        let edges = (1..grid.columns).map(|column| grid.position((column, 0)).0 - GAP / 2);
        Frame { width: grid.width, height: grid.height, top: grid.margin_y, edges: edges.collect() }
    }

    /// The same after making it larger or smaller.
    pub fn scaled(grid: &Grid, scaler: &Scaler) -> Frame {
        let frame = Frame::new(grid);
        Frame {
            width: scaler.to.0,
            height: scaler.to.1,
            top: scaler.y(frame.top),
            edges: frame.edges.into_iter().map(|x| scaler.x(x)).collect(),
        }
    }
}

/// The last row stays free: in most terminals, an image there would scroll everything.
pub fn free_rows() -> usize {
    let is_safe = std::env::var("TERM_PROGRAM").is_ok_and(|name| name == "madang");
    usize::from(!is_safe)
}

/// Where the image comes from.
pub trait Source {
    /// The image for a terminal of this size, in cells, and with cells of this size, in pixels.
    /// None if there is none.
    fn frame(&mut self, terminal: Size, cell: Size) -> Option<Frame>;
    /// The pixels of the dock, and whether it is a new one. None if it is off.
    fn load(&mut self) -> Option<(Vec<Pixel>, bool)>;
    /// A key or a touch, in pixels of the dock.
    fn input(&mut self, input: Input);
    /// How long after an image the next one is drawn.
    fn pause(&self) -> Duration {
        STEP
    }
    /// Whether the letters are text, and not shortcuts.
    fn is_writing(&self) -> bool {
        false
    }
    /// Something to say when it is closed.
    fn notice(&self) -> Option<String> {
        None
    }
}

/// Shows the dock of the service of this device if there is one, unless that of this computer is
/// asked for.
pub fn view(only_blocks: bool, only_local: bool) -> Result<(), String> {
    let terminal = Terminal::open()?;
    let remote = if only_local { None } else { remote_source() };
    let source = match remote {
        Some(source) => source,
        None => {
            #[cfg(any(windows, target_os = "linux"))]
            crate::connect::keep_sending();
            Box::new(Local::open()?)
        }
    };
    let cell = if only_blocks { None } else { capabilities::sixel_cell_size() };
    let mut view = View::new(source, cell);
    while view.draw() && view.read_input() {}
    drop(terminal);
    if let Some(notice) = view.source.notice() {
        println!("{notice}");
    }
    Ok(())
}

#[cfg(target_os = "linux")]
fn remote_source() -> Option<Box<dyn Source>> {
    Some(Box::new(remote::Remote::open()?))
}

#[cfg(not(target_os = "linux"))]
fn remote_source() -> Option<Box<dyn Source>> {
    None
}

struct View {
    source: Box<dyn Source>,
    /// Pixels of a cell; None if the terminal has no images.
    cell: Option<Size>,
    size: Size,
    pixels: Option<PixelView>,
    blocks: BlockView,
    /// Whether the last thing drawn was an image.
    shows_pixels: bool,
    /// The background of the theme.
    page: Pixel,
    repeat_at: Option<Instant>,
    parser: Parser,
    next_step: Instant,
}

/// What is around the dock looks like the dock. If it is black, the terminal knows better.
fn clear_screen(page: Pixel) -> String {
    let [_, red, green, blue] = page.to_be_bytes();
    let color = if page == BLACK { String::new() } else { format!("\x1b[48;2;{red};{green};{blue}m") };
    format!("\x1b[0m{color}\x1b[2J\x1b[0m")
}

impl View {
    fn new(source: Box<dyn Source>, cell: Option<Size>) -> View {
        View {
            source,
            cell,
            size: (0, 0),
            pixels: None,
            blocks: BlockView::new(),
            shows_pixels: false,
            page: BLACK,
            repeat_at: None,
            parser: Parser::default(),
            next_step: Instant::now(),
        }
    }

    /// False if the terminal is gone.
    fn draw(&mut self) -> bool {
        let start = Instant::now();
        self.next_step = start + self.source.pause();
        let mut output = String::new();
        if self.update_size(start) {
            output += RENEW;
            self.shows_pixels = false;
        }
        match self.draw_pixels() {
            Some(update) => {
                if !self.shows_pixels {
                    output += &clear_screen(self.page);
                }
                self.shows_pixels = true;
                output += &update;
            }
            None => {
                if self.shows_pixels {
                    self.blocks.forget();
                }
                self.shows_pixels = false;
                output += &self.blocks.draw(&run_dir(), self.size, seconds(SystemTime::now()));
            }
        }
        // between these marks, the terminal shows everything at once
        output.is_empty() || write_out(&format!("\x1b[?2026h{output}\x1b[?2026l"))
    }

    /// True if the window changed.
    fn update_size(&mut self, now: Instant) -> bool {
        let size = terminal_size();
        let has_changed = size != self.size;
        if has_changed {
            self.size = size;
            self.repeat_at = Some(now + SETTLE);
        }
        let has_settled = self.repeat_at.is_some_and(|time| now >= time);
        if has_settled {
            self.repeat_at = None;
        }
        if has_changed || has_settled {
            self.blocks.forget();
            if let Some(pixels) = &mut self.pixels {
                pixels.forget();
            }
        }
        has_changed
    }

    /// None if images are not possible now.
    fn draw_pixels(&mut self) -> Option<String> {
        let cell = self.cell?;
        let frame = self.source.frame(self.size, cell)?;
        if self.pixels.as_ref().is_none_or(|pixels| pixels.frame != frame) {
            self.pixels = Some(PixelView::new(frame, cell));
            self.shows_pixels = false;
        }
        let pixels = self.pixels.as_mut()?;
        if !pixels.fits(self.size) {
            return None;
        }
        let (image, is_new) = self.source.load()?;
        // the corner is always the background of the theme
        let page = image.first().copied().unwrap_or(BLACK);
        if page != self.page {
            self.page = page;
            self.shows_pixels = false;
        }
        if is_new || !self.shows_pixels {
            pixels.forget();
        }
        Some(pixels.update(image, self.size))
    }

    /// Until the next step, or until something is touched. False if it is time to end.
    fn read_input(&mut self) -> bool {
        let mut wait = self.next_step.saturating_duration_since(Instant::now()).max(LEAST_WAIT);
        loop {
            let Some(keys) = read_keys(wait.as_millis() as u64) else { return false };
            let inputs = match keys.is_empty() {
                true if wait.is_zero() => return true,
                true => self.parser.finish().into_iter().collect(),
                false => self.parser.read(&keys),
            };
            for input in inputs {
                let is_writing = self.shows_pixels && self.source.is_writing();
                let Some(input) = (if is_writing { Some(input) } else { input.shortcut() }) else { continue };
                if input == Input::Quit {
                    return false;
                }
                let pixels = self.pixels.as_ref().filter(|_| self.shows_pixels);
                let convert = |x, y| Some(pixels?.pixel_at((x, y), self.size));
                if let Some(input) = input.map_position(convert) {
                    self.source.input(input);
                }
            }
            if keys.is_empty() {
                return true;
            }
            wait = Duration::ZERO; // everything there is, before drawing again
        }
    }
}
