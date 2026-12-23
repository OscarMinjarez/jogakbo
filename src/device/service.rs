//! service: keeps the dock on the screen, and attends to whoever touches it.
use super::console::Console;
use super::framebuffer::Framebuffer;
use super::pipes::{self, TOUCHES};
use super::touch::TouchScreen;
use crate::computer::SYSTEM_CONFIG;
use crate::config::{self, Config};
use crate::dock::{to_bytes, Dock, Output};
use crate::graphics::Image;
use crate::input::Input;
use crate::lang::fill;
use crate::tiles::seconds;
use crate::update::Checker;
use crate::{PUBLIC, RUN};
use std::fs::{self, DirBuilder, File, OpenOptions};
use std::io::{self, Read};
use std::os::fd::AsRawFd;
use std::os::unix::fs::{DirBuilderExt, FileExt, OpenOptionsExt};
use std::path::Path;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant, SystemTime};

const USUAL_CONSOLE: usize = 7;
const STEP: Duration = Duration::from_millis(200);
/// Between two images while something is moved: about 60 per second.
const TOUCH_PAUSE: Duration = Duration::from_millis(15);
const FIND_TOUCH: Duration = Duration::from_secs(10);
const MAX_LINE: usize = 200;

static STOP: AtomicBool = AtomicBool::new(false);

extern "C" fn on_signal(_: libc::c_int) {
    STOP.store(true, Ordering::Relaxed);
}

pub fn service() -> Result<(), String> {
    let config = Config::load();
    let screen = Rc::new(Framebuffer::open(&config)?);
    eprintln!("{}", screen.description);
    for signal in [libc::SIGTERM, libc::SIGINT, libc::SIGHUP] {
        unsafe {
            libc::signal(signal, on_signal as extern "C" fn(libc::c_int) as libc::sighandler_t);
        }
    }
    let copy = create_copy(&screen).map_err(|e| format!("{PUBLIC}: {e}"))?;
    let _console = Console::open(config.number("tty", 1, 63).unwrap_or(USUAL_CONSOLE) as i32)?;
    let output = Box::new(Panel { screen: screen.clone(), copy });
    let mut dock = Dock::new(Path::new(RUN), screen.width, screen.height, Some(output), &config);
    let mut touches = Touches::new(screen);
    let updates = Checker::start(&config);

    while !STOP.load(Ordering::Relaxed) {
        let next_step = Instant::now() + STEP;
        dock.notice = updates.notice();
        dock.paint(now()).map_err(|e| fill("Cannot draw: {}", &[&e]))?;
        touches.find_screen();
        while let Some(inputs) = touches.wait(next_step) {
            for input in &inputs {
                dock.input(*input, now());
            }
            if inputs.is_empty() {
                continue;
            }
            attend(&mut dock);
            dock.paint_touched(now()).map_err(|e| fill("Cannot draw: {}", &[&e]))?;
            thread::sleep(TOUCH_PAUSE);
        }
    }
    Ok(())
}

fn now() -> f64 {
    seconds(SystemTime::now())
}

/// What the dock wants after a touch.
fn attend(dock: &mut Dock) {
    if let Some(places) = dock.new_places.take() {
        if let Err(e) = config::save(Path::new(SYSTEM_CONFIG), &places) {
            eprintln!("{SYSTEM_CONFIG}: {e}");
        }
    }
    pipes::ask_the_pc(std::mem::take(&mut dock.commands));
}

/// The screen, plus a copy of the image for whoever watches from a terminal.
struct Panel {
    screen: Rc<Framebuffer>,
    copy: File,
}

impl Output for Panel {
    fn rect(&mut self, image: &Image, x: usize, y: usize, width: usize, height: usize) -> io::Result<()> {
        for row in y..y + height {
            let start = row * image.width + x;
            self.copy.write_all_at(&to_bytes(&image.pixels[start..start + width]), start as u64 * 4)?;
        }
        self.screen.draw(image, x, y, width, height)
    }

    fn refresh(&mut self, image: &Image) -> io::Result<()> {
        self.copy.write_all_at(&to_bytes(&image.pixels), 0)?;
        self.screen.draw(image, 0, 0, image.width, image.height)
    }
}

/// A new file each time: whoever watches may still have the old one open.
fn create_copy(screen: &Framebuffer) -> io::Result<File> {
    DirBuilder::new().recursive(true).mode(0o755).create(PUBLIC)?;
    let path = format!("{PUBLIC}/canvas");
    let _ = fs::remove_file(&path);
    fs::write(format!("{PUBLIC}/size"), format!("{} {}\n", screen.width, screen.height))?;
    let copy = OpenOptions::new().write(true).create_new(true).mode(0o644).open(&path)?;
    copy.set_len((screen.width * screen.height * 4) as u64)?;
    Ok(copy)
}

/// The fingers on the screen, and what is touched in a terminal that shows it.
struct Touches {
    screen: Rc<Framebuffer>,
    touch_screen: Option<TouchScreen>,
    find_at: Instant,
    terminal: Option<File>,
    /// A line from the terminal that is not complete.
    pending: String,
}

impl Touches {
    fn new(screen: Rc<Framebuffer>) -> Touches {
        Touches {
            screen,
            touch_screen: None,
            find_at: Instant::now(),
            terminal: pipes::open_for_reading(TOUCHES, libc::O_NONBLOCK),
            pending: String::new(),
        }
    }

    /// It can appear later, or be another one.
    fn find_screen(&mut self) {
        if self.touch_screen.is_none() && Instant::now() >= self.find_at {
            self.touch_screen = TouchScreen::find();
            self.find_at = Instant::now() + FIND_TOUCH;
        }
    }

    /// Waits for something to be touched. None if the time comes first.
    fn wait(&mut self, until: Instant) -> Option<Vec<Input>> {
        let left = until.saturating_duration_since(Instant::now()).as_millis() as i32;
        let watch = |file: Option<&File>| libc::pollfd {
            fd: file.map_or(-1, |file| file.as_raw_fd()),
            events: libc::POLLIN,
            revents: 0,
        };
        let mut files = [watch(self.touch_screen.as_ref().map(|t| &t.file)), watch(self.terminal.as_ref())];
        if left == 0 || unsafe { libc::poll(files.as_mut_ptr(), files.len() as _, left) } <= 0 {
            return None;
        }
        let mut inputs = vec![];
        if files[0].revents != 0 {
            match self.touch_screen.as_mut().and_then(|touch_screen| touch_screen.read(&self.screen)) {
                Some(touched) => inputs.extend(touched),
                None => self.touch_screen = None,
            }
        }
        if files[1].revents != 0 {
            inputs.extend(self.read_terminal());
        }
        Some(inputs)
    }

    fn read_terminal(&mut self) -> Vec<Input> {
        let mut buffer = [0; 4096];
        let count = self.terminal.as_mut().and_then(|terminal| terminal.read(&mut buffer).ok()).unwrap_or(0);
        self.pending += &String::from_utf8_lossy(&buffer[..count]);
        let mut inputs = vec![];
        while let Some((line, rest)) = self.pending.split_once('\n') {
            inputs.extend(Input::from_line(line));
            self.pending = rest.to_string();
        }
        if self.pending.len() > MAX_LINE {
            self.pending.clear();
        }
        inputs
    }
}
