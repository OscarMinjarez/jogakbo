//! service: keeps the dock on the screen, and attends to whoever touches it.
use super::announce;
use super::console::Console;
use super::framebuffer::Framebuffer;
use super::pipes::{self, TOUCHES};
use super::placement::{Area, Placement};
use super::power::Power;
use super::touch::TouchScreen;
use crate::computer::{SYSTEM_CONFIG, SYSTEM_HOME};
use crate::config::{self, Config};
use crate::dock::{to_bytes, Dock, Output};
use crate::graphics::{Grid, Image};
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
    let mut config = Config::load();
    let (mut dock, mut touches) = open_dock(&config)?;
    for signal in [libc::SIGTERM, libc::SIGINT, libc::SIGHUP] {
        unsafe {
            libc::signal(signal, on_signal as extern "C" fn(libc::c_int) as libc::sighandler_t);
        }
    }
    let _copy = PublicCopy;
    let _console = Console::open(config.number("tty", 1, 63).unwrap_or(USUAL_CONSOLE) as i32)?;
    let updates = Checker::start(&config);
    announce::start();
    let mut power = Power::open(&config);
    dock.saves_power = power.as_ref().map(Power::can_save);

    let mut changes: Vec<(String, String)> = vec![];

    while !STOP.load(Ordering::Relaxed) {
        // by a touch, or because somebody edited its theme
        if dock.is_outdated {
            config = with_saved_places(&config);
            changes.drain(..).for_each(|(name, value)| config.set(&name, &value));
            let custom = dock.custom;
            (dock, touches) = open_dock(&config)?;
            dock.keep(custom);
            if let Some(power) = &mut power {
                power.configure(&config);
            }
            dock.saves_power = power.as_ref().map(Power::can_save);
        }
        if let Some(power) = &mut power {
            power.update(&dock.presence(now()), dock.news());
        }
        let is_off = power.as_ref().is_some_and(Power::is_off);
        touches.only_wake = is_off;
        let next_step = Instant::now() + power.as_ref().map_or(STEP, Power::step);
        dock.notice = updates.notice();
        dock.paint(now()).map_err(|e| fill("Cannot draw: {}", &[&e]))?;
        touches.find_screen();
        while let Some(inputs) = touches.wait(next_step) {
            if let Some(power) = power.as_mut().filter(|_| std::mem::take(&mut touches.is_touched)) {
                power.wake();
                if is_off {
                    break;
                }
                power.update(&dock.presence(now()), dock.news());
            }
            for input in &inputs {
                dock.input(*input, now());
            }
            if inputs.is_empty() {
                continue;
            }
            changes.extend(attend(&mut dock));
            if dock.is_outdated {
                break;
            }
            dock.paint_touched(now()).map_err(|e| fill("Cannot draw: {}", &[&e]))?;
            thread::sleep(TOUCH_PAUSE);
        }
    }
    Ok(())
}

/// Tiles may have been moved since the service started.
fn with_saved_places(config: &Config) -> Config {
    let mut new = Config::load();
    // these are only read when it starts
    for name in ["language", "rotation", "screen", "tty"] {
        new.set(name, config.get(name).unwrap_or("auto"));
    }
    new
}

/// The dock on the screen, and what is touched on it.
fn open_dock(config: &Config) -> Result<(Dock, Touches), String> {
    let screen = Rc::new(Framebuffer::open(config)?);
    eprintln!("{}", screen.description);
    let on_screen = (screen.width, screen.height);
    let chosen = config.grid().map(|(columns, rows)| Grid::size_for(columns, rows));
    let placement = chosen.map(|size| Rc::new(Placement::new(size, on_screen)));
    let size = chosen.unwrap_or(on_screen);
    let copy = create_copy(size).map_err(|e| format!("{PUBLIC}: {e}"))?;
    let scaled = placement.clone().map(|placement| (placement.blank(), placement));
    let output = Box::new(Panel { screen: screen.clone(), scaled, copy });
    let folders = (Path::new(RUN), Path::new(SYSTEM_HOME));
    let dock = Dock::new(folders, size.0, size.1, Some(output), config);
    Ok((dock, Touches::new(screen, placement)))
}

fn now() -> f64 {
    seconds(SystemTime::now())
}

/// What the dock wants after a touch. Returns what was saved.
fn attend(dock: &mut Dock) -> Vec<(String, String)> {
    let changes = std::mem::take(&mut dock.changes);
    if !changes.is_empty() {
        save(&changes);
    }
    pipes::ask_the_pc(std::mem::take(&mut dock.commands));
    changes
}

fn save(values: &[(String, String)]) {
    if let Err(e) = config::save(Path::new(SYSTEM_CONFIG), values) {
        eprintln!("{SYSTEM_CONFIG}: {e}");
    }
}

/// The screen, plus a copy of the image for whoever watches from a terminal.
struct Panel {
    screen: Rc<Framebuffer>,
    /// What the screen shows, if it does not have the size of the dock.
    scaled: Option<(Image, Rc<Placement>)>,
    copy: File,
}

impl Output for Panel {
    fn rect(&mut self, image: &Image, x: usize, y: usize, width: usize, height: usize) -> io::Result<()> {
        for row in y..y + height {
            let start = row * image.width + x;
            self.copy.write_all_at(&to_bytes(&image.pixels[start..start + width]), start as u64 * 4)?;
        }
        self.draw(image, (x, y, width, height))
    }

    fn refresh(&mut self, image: &Image) -> io::Result<()> {
        self.copy.write_all_at(&to_bytes(&image.pixels), 0)?;
        self.draw(image, (0, 0, image.width, image.height))?;
        match &self.scaled {
            // also what is around the dock
            Some((whole, _)) => self.screen.draw(whole, 0, 0, whole.width, whole.height),
            None => Ok(()),
        }
    }
}

impl Panel {
    fn draw(&mut self, image: &Image, area: Area) -> io::Result<()> {
        let (image, (x, y, width, height)) = match &mut self.scaled {
            Some((whole, placement)) => {
                let area = placement.update(image, area, whole);
                (&*whole, area)
            }
            None => (image, area),
        };
        self.screen.draw(image, x, y, width, height)
    }
}

/// A new file each time: whoever watches may still have the old one open.
fn create_copy((width, height): (usize, usize)) -> io::Result<File> {
    DirBuilder::new().recursive(true).mode(0o755).create(PUBLIC)?;
    let path = format!("{PUBLIC}/canvas");
    let _ = fs::remove_file(&path);
    fs::write(format!("{PUBLIC}/size"), format!("{width} {height}\n"))?;
    let copy = OpenOptions::new().write(true).create_new(true).mode(0o644).open(&path)?;
    copy.set_len((width * height * 4) as u64)?;
    Ok(copy)
}

/// Dropping it, nobody sees an old image as if it were the dock.
struct PublicCopy;

impl Drop for PublicCopy {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(PUBLIC);
    }
}

/// The fingers on the screen, and what is touched in a terminal that shows it.
struct Touches {
    screen: Rc<Framebuffer>,
    placement: Option<Rc<Placement>>,
    touch_screen: Option<TouchScreen>,
    find_at: Instant,
    terminal: Option<File>,
    /// The glass was touched since the last time somebody looked.
    is_touched: bool,
    /// The screen is off: a touch only turns it on.
    only_wake: bool,
    /// That finger is still there.
    is_waking: bool,
    /// A line from the terminal that is not complete.
    pending: String,
}

impl Touches {
    fn new(screen: Rc<Framebuffer>, placement: Option<Rc<Placement>>) -> Touches {
        Touches {
            screen,
            placement,
            touch_screen: None,
            find_at: Instant::now(),
            terminal: pipes::open_for_reading(TOUCHES, libc::O_NONBLOCK),
            is_touched: false,
            only_wake: false,
            is_waking: false,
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
                Some(touched) => {
                    self.is_touched |= !touched.is_empty();
                    let touched = self.without_waking(touched);
                    let placement = self.placement.as_ref();
                    let convert = |x, y| Some(placement.map_or((x, y), |place| place.point((x, y))));
                    inputs.extend(touched.into_iter().filter_map(|input| input.map_position(convert)));
                }
                None => self.touch_screen = None,
            }
        }
        if files[1].revents != 0 {
            inputs.extend(self.read_terminal());
        }
        Some(inputs)
    }

    /// Nobody wants to pause the music only to see the dock.
    fn without_waking(&mut self, touched: Vec<Input>) -> Vec<Input> {
        self.is_waking |= self.only_wake && !touched.is_empty();
        if !self.is_waking {
            return touched;
        }
        self.is_waking = !touched.iter().any(|input| matches!(input, Input::Release(..)));
        vec![]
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
