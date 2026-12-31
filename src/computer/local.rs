//! The dock of this same computer, in a terminal: without a tablet and without SSH.
use super::launch::Launcher;
use super::scripts::Scripts;
use super::{run_dir, user_config, user_dir};
use crate::config::{self, Config};
use crate::dock::Dock;
use crate::graphics::{are_same, Grid, Pixel, Scaler};
use crate::input::{Command, Input};
use crate::terminal::{free_rows, Frame, Size, Source, STEP};
use crate::tiles::custom::RESULT_PREFIX;
use crate::tiles::seconds;
use crate::tiles::Custom;
use crate::update::Checker;
use crate::RUN;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};
use std::{env, fs, io};

/// The largest dock, unless the number of tiles was chosen: 7x4.
const MAX_SIZE: Size = (1280, 800);
/// With a chosen number of tiles, the image fills the window up to this size.
const MAX_IMAGE: Size = (2560, 1600);
/// Smaller than this, compared with the usual, nothing could be read.
const LEAST_SCALE: usize = 4;
/// What the terminal may need above the image.
const SPARE_ROWS: usize = 5;
const STEP_SECONDS: f64 = 0.17;
/// While there is music, unless the cat has a pose for each beat.
const DANCE_STEP: Duration = Duration::from_millis(100);
const DATA_FILES: [&str; 8] =
    [".music", ".photo", ".weather", ".messages", ".pc", ".apps", ".volumes", ".beat"];

/// Draws the dock in memory, as big as the terminal allows.
pub struct Local {
    run: PathBuf,
    config: Config,
    updates: Checker,
    dock: Option<Dock>,
    /// Only if the number of tiles was chosen.
    view: Option<ScaledView>,
    is_new: bool,
    /// The tiles of the person survive a change of size or of theme, which needs another dock.
    custom: Option<Custom>,
    scripts: Scripts,
    launcher: Launcher,
    /// When the animations took their last step.
    last_step: f64,
    /// None if the data comes from another PC, to the service of this device.
    #[cfg(any(windows, target_os = "linux"))]
    data: Option<OwnData>,
    _mark: Mark,
}

impl Local {
    pub fn open() -> Result<Local, String> {
        let run = run_dir();
        if run != Path::new(RUN) {
            prepare(&run).map_err(|e| format!("{}: {e}", run.display()))?;
        }
        let config = Config::load();
        Ok(Local {
            updates: Checker::start(&config),
            config,
            dock: None,
            view: None,
            is_new: false,
            custom: None,
            scripts: Scripts::new(&run),
            launcher: Launcher::default(),
            last_step: 0.0,
            #[cfg(any(windows, target_os = "linux"))]
            data: (run != Path::new(RUN)).then(|| OwnData::start(&run)),
            _mark: Mark::new(&user_dir()),
            run,
        })
    }

    fn drop_dock(&mut self) {
        if let Some(dock) = self.dock.take() {
            self.custom = Some(dock.custom);
        }
    }

    /// Does what the dock wants. If it needs another one, it is made the next time it is drawn.
    fn attend(&mut self) {
        let Some(dock) = &mut self.dock else { return };
        let commands = std::mem::take(&mut dock.commands);
        let changes = std::mem::take(&mut dock.changes);
        for (name, start) in std::mem::take(&mut dock.launches) {
            self.launcher.start(name, start);
        }
        if !changes.is_empty() {
            let _ = config::save(&user_config(), &changes);
            for (name, value) in &changes {
                self.config.set(name, value);
            }
        }
        for command in commands {
            self.obey(command);
        }
    }

    #[cfg(any(windows, target_os = "linux"))]
    fn obey(&mut self, command: Command) {
        match &self.data {
            Some(data) => super::obey(command, &data.mixer, &data.apps),
            // the data is of another PC, and so are its buttons
            #[cfg(target_os = "linux")]
            None => crate::device::pipes::ask_the_pc(vec![command]),
            #[cfg(windows)]
            None => {}
        }
    }

    /// There is nobody to obey yet.
    #[cfg(not(any(windows, target_os = "linux")))]
    fn obey(&mut self, _: Command) {}
}

/// Creates the folder, without the data from the last time.
fn prepare(run: &Path) -> io::Result<()> {
    let mut builder = fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(run)?;
    for file in DATA_FILES {
        let _ = fs::remove_file(run.join(file));
    }
    for entry in fs::read_dir(run)?.flatten() {
        if entry.file_name().to_string_lossy().starts_with(RESULT_PREFIX) {
            let _ = fs::remove_file(entry.path());
        }
    }
    Ok(())
}

impl Source for Local {
    fn frame(&mut self, (columns, rows): Size, (cell_width, cell_height): Size) -> Option<Frame> {
        let chosen = self.config.grid();
        let max = if chosen.is_some() { MAX_IMAGE } else { MAX_SIZE };
        let width = (columns * cell_width).min(max.0);
        let height = (rows.saturating_sub(free_rows()) * cell_height).saturating_sub(SPARE_ROWS).min(max.1);
        let (dock_width, dock_height) =
            chosen.map_or((width, height), |(columns, rows)| Grid::size_for(columns, rows));
        let grid = Grid::new(dock_width, dock_height);
        let is_tiny = width * LEAST_SCALE < dock_width || height * LEAST_SCALE < dock_height;
        if grid.columns == 0 || grid.rows == 0 || is_tiny {
            self.drop_dock();
            self.scripts.set(vec![]); // nobody sees them
            return None;
        }
        if self.dock.as_ref().is_none_or(|dock| dock.grid != grid || dock.is_outdated) {
            self.drop_dock();
            let folders = (self.run.as_path(), &*user_dir());
            let mut dock = Dock::new(folders, dock_width, dock_height, None, &self.config);
            if let Some(custom) = self.custom.take() {
                dock.keep(custom);
            }
            dock.can_run_scripts = self.run != Path::new(RUN);
            self.dock = Some(dock);
            self.is_new = true;
            self.last_step = 0.0;
        }
        if chosen.is_none() {
            self.view = None;
            return Some(Frame::new(&grid));
        }
        let is_same = |view: &ScaledView| {
            view.space == (width, height) && view.scaler.from == (dock_width, dock_height)
        };
        if !self.view.as_ref().is_some_and(is_same) {
            self.view = Some(ScaledView::new((dock_width, dock_height), (width, height)));
        }
        self.view.as_ref().map(|view| Frame::scaled(&grid, &view.scaler))
    }

    fn load(&mut self) -> Option<(Vec<Pixel>, bool)> {
        let dock = self.dock.as_mut()?;
        let now = seconds(SystemTime::now());
        for (name, is_good) in self.launcher.finished() {
            dock.finish(&name, is_good, now);
        }
        if (0.0..STEP_SECONDS).contains(&(now - self.last_step)) {
            dock.paint_touched(now).ok()?;
            if dock.is_dancing() {
                dock.paint_dance(now).ok()?;
            }
        } else {
            self.last_step = now;
            dock.notice = self.updates.notice();
            dock.paint(now).ok()?;
            if dock.can_run_scripts {
                self.scripts.set(dock.jobs());
            }
        }
        // an action that has ended can start another one
        self.attend();
        let image = &self.dock.as_ref()?.image().pixels;
        let image = self.view.as_mut().map_or_else(|| image.clone(), |view| view.scale(image));
        Some((image, std::mem::take(&mut self.is_new)))
    }

    fn notice(&self) -> Option<String> {
        self.updates.notice()
    }

    fn pause(&self) -> Duration {
        let Some(dock) = self.dock.as_ref().filter(|dock| dock.is_dancing()) else { return STEP };
        dock.until_next_image(seconds(SystemTime::now())).map_or(DANCE_STEP, Duration::from_secs_f64)
    }

    fn is_writing(&self) -> bool {
        self.dock.as_ref().is_some_and(Dock::is_writing)
    }

    fn input(&mut self, input: Input) {
        let view = self.view.as_ref();
        let convert = |x, y| Some(view.map_or((x, y), |view| view.scaler.point((x, y))));
        let (Some(dock), Some(input)) = (&mut self.dock, input.map_position(convert)) else { return };
        dock.input(input, seconds(SystemTime::now()));
        self.attend();
    }
}

/// The dock, larger or smaller, for its tiles to fill the window.
struct ScaledView {
    scaler: Scaler,
    space: Size,
    /// The last image, before and after.
    source: Vec<Pixel>,
    result: Vec<Pixel>,
}

impl ScaledView {
    fn new(size: Size, space: Size) -> ScaledView {
        let scaler = Scaler::filling(size, space);
        let result = vec![0; scaler.to.0 * scaler.to.1];
        ScaledView { scaler, space, source: vec![], result }
    }

    /// Only what changed is made again, in strips.
    fn scale(&mut self, image: &[Pixel]) -> Vec<Pixel> {
        const STRIP: usize = 16;
        let (width, height) = self.scaler.from;
        if self.source.is_empty() {
            self.scaler.update(image, 0..width, 0..height, &mut self.result);
            self.source = image.to_vec();
        }
        for top in (0..height).step_by(STRIP) {
            let rows = top..(top + STRIP).min(height);
            let Some(columns) = self.changed_columns(image, rows.clone()) else { continue };
            self.scaler.update(image, columns, rows.clone(), &mut self.result);
            let pixels = rows.start * width..rows.end * width;
            self.source[pixels.clone()].copy_from_slice(&image[pixels]);
        }
        self.result.clone()
    }

    /// From the first one to the last one, in some rows. None if nothing changed.
    fn changed_columns(&self, image: &[Pixel], rows: Range<usize>) -> Option<Range<usize>> {
        const PIECE: usize = 40;
        let width = self.scaler.from.0;
        let has_changed = |left: usize| {
            let right = (left + PIECE).min(width);
            let mut lines = rows.clone().map(|y| y * width + left..y * width + right);
            lines.any(|line| !are_same(&image[line.clone()], &self.source[line]))
        };
        let mut pieces = (0..width).step_by(PIECE);
        let first = pieces.find(|&left| has_changed(left))?;
        let last = pieces.rev().find(|&left| has_changed(left)).unwrap_or(first);
        Some(first..(last + PIECE).min(width))
    }
}

/// What this PC knows, stored where the dock reads it.
#[cfg(any(windows, target_os = "linux"))]
struct OwnData {
    _feeder: Option<super::feeder::Feeder>,
    mixer: super::mixer::Mixer,
    apps: super::apps::Apps,
}

#[cfg(any(windows, target_os = "linux"))]
impl OwnData {
    fn start(run: &Path) -> OwnData {
        use super::{apps::Apps, feeder::Feeder, mixer::Mixer};
        use crate::receive::feed;

        let feeder = Feeder::start(&user_dir()).map(|(feeder, output)| {
            let run = run.to_path_buf();
            std::thread::spawn(move || feed(output, &run, || true));
            feeder
        });
        let store = |run: &Path| {
            let run = run.to_path_buf();
            move |line: &str| {
                let _ = feed(line.as_bytes(), &run, || true);
            }
        };
        #[cfg(windows)]
        super::rhythm::start(store(run));
        OwnData { _feeder: feeder, mixer: Mixer::start(store(run)), apps: Apps::start(store(run)) }
    }
}

/// While the dock is open, a file says where the program is, so that the hook of Claude Code can
/// call it.
struct Mark(PathBuf);

impl Mark {
    fn new(dir: &Path) -> Mark {
        let path = dir.join("exe");
        if let Ok(program) = env::current_exe() {
            let program = program.display().to_string().replace('\\', "/");
            let _ = fs::create_dir_all(dir).and_then(|_| fs::write(&path, format!("{program}\n")));
        }
        Mark(path)
    }
}

impl Drop for Mark {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}
