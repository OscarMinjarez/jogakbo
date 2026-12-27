//! The dock of this same computer, in a terminal: without a tablet and without SSH.
use super::launch::Launcher;
use super::scripts::Scripts;
use super::{run_dir, user_config, user_dir};
use crate::config::{self, Config};
use crate::dock::{grid_to_config, Dock};
use crate::graphics::{Grid, Pixel, Scaler};
use crate::input::{Command, Input};
use crate::terminal::{Frame, Size, Source};
use crate::tiles::custom::{Timers, RESULT_PREFIX};
use crate::tiles::seconds;
use crate::update::Checker;
use crate::RUN;
use std::path::{Path, PathBuf};
use std::time::SystemTime;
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
const DATA_FILES: [&str; 5] = [".music", ".weather", ".messages", ".pc", ".volumes"];

/// Draws the dock in memory, as big as the terminal allows.
pub struct Local {
    run: PathBuf,
    config: Config,
    updates: Checker,
    dock: Option<Dock>,
    /// Only if the number of tiles was chosen.
    view: Option<ScaledView>,
    is_new: bool,
    /// They survive a change of size, which needs another dock.
    timers: Timers,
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
            timers: Timers::default(),
            scripts: Scripts::new(&run, &tiles_dir()),
            launcher: Launcher::new(&tiles_dir()),
            last_step: 0.0,
            #[cfg(any(windows, target_os = "linux"))]
            data: (run != Path::new(RUN)).then(|| OwnData::start(&run)),
            _mark: Mark::new(&user_dir()),
            run,
        })
    }

    fn drop_dock(&mut self) {
        if let Some(mut dock) = self.dock.take() {
            self.timers = std::mem::take(&mut dock.custom.timers);
        }
    }

    fn obey(&mut self, command: Command) {
        #[cfg(any(windows, target_os = "linux"))]
        if let Some(data) = &self.data {
            super::obey(command, &data.mixer);
        }
        #[cfg(not(any(windows, target_os = "linux")))]
        drop(command); // there is nobody to obey yet
    }
}

/// Where the tiles made by the person are.
fn tiles_dir() -> PathBuf {
    user_dir().join("tiles")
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
        let height = (rows.saturating_sub(1) * cell_height).saturating_sub(SPARE_ROWS).min(max.1);
        let (dock_width, dock_height) =
            chosen.map_or((width, height), |(columns, rows)| Grid::size_for(columns, rows));
        let grid = Grid::new(dock_width, dock_height);
        let is_tiny = width * LEAST_SCALE < dock_width || height * LEAST_SCALE < dock_height;
        if grid.columns == 0 || grid.rows == 0 || is_tiny {
            self.drop_dock();
            self.scripts.set(vec![]); // nobody sees them
            return None;
        }
        if self.dock.as_ref().is_none_or(|dock| dock.grid != grid) {
            self.drop_dock();
            let folders = (self.run.as_path(), tiles_dir());
            let mut dock = Dock::new((folders.0, &folders.1), dock_width, dock_height, None, &self.config);
            dock.custom.timers = std::mem::take(&mut self.timers);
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
            dock.finish(&name, is_good);
        }
        if (0.0..STEP_SECONDS).contains(&(now - self.last_step)) {
            dock.paint_touched(now).ok()?;
        } else {
            self.last_step = now;
            dock.notice = self.updates.notice();
            dock.paint(now).ok()?;
            if dock.can_run_scripts {
                self.scripts.set(dock.jobs());
            }
        }
        let image = &dock.image().pixels;
        let image = self.view.as_mut().map_or_else(|| image.clone(), |view| view.scale(image));
        Some((image, std::mem::take(&mut self.is_new)))
    }

    fn notice(&self) -> Option<String> {
        self.updates.notice()
    }

    fn is_writing(&self) -> bool {
        self.dock.as_ref().is_some_and(Dock::is_writing)
    }

    fn input(&mut self, input: Input) {
        let view = self.view.as_ref();
        let convert = |x, y| Some(view.map_or((x, y), |view| view.scaler.point((x, y))));
        let (Some(dock), Some(input)) = (&mut self.dock, input.map_position(convert)) else { return };
        dock.input(input, seconds(SystemTime::now()));
        let commands = std::mem::take(&mut dock.commands);
        for launch in std::mem::take(&mut dock.launches) {
            self.launcher.start(launch);
        }
        if let Some(places) = dock.new_places.take() {
            let _ = config::save(&user_config(), &places);
            for (tile, place) in &places {
                self.config.set(tile, place);
            }
        }
        if let Some(grid) = dock.new_grid.take() {
            // the dock is made again the next time it is drawn
            let (name, value) = grid_to_config(grid);
            self.config.set(name, &value);
            let _ = config::save(&user_config(), &[(name, value)]);
        }
        for command in commands {
            self.obey(command);
        }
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
        let scaler = Scaler::new(size, space);
        let result = vec![0; scaler.to.0 * scaler.to.1];
        ScaledView { scaler, space, source: vec![], result }
    }

    /// Only what changed is made again, in strips.
    fn scale(&mut self, image: &[Pixel]) -> Vec<Pixel> {
        const STRIP: usize = 16;
        let (width, height) = self.scaler.from;
        for top in (0..height).step_by(STRIP) {
            let bottom = (top + STRIP).min(height);
            let pixels = top * width..bottom * width;
            if self.source.is_empty() || self.source[pixels.clone()] != image[pixels.clone()] {
                self.scaler.update(image, 0..width, top..bottom, &mut self.result);
            }
        }
        self.source = image.to_vec();
        self.result.clone()
    }
}

/// What this PC knows, stored where the dock reads it.
#[cfg(any(windows, target_os = "linux"))]
struct OwnData {
    _feeder: Option<super::feeder::Feeder>,
    mixer: super::mixer::Mixer,
}

#[cfg(any(windows, target_os = "linux"))]
impl OwnData {
    fn start(run: &Path) -> OwnData {
        use super::{feeder::Feeder, mixer::Mixer};
        use crate::receive::feed;

        let feeder = Feeder::start(&user_dir()).map(|(feeder, output)| {
            let run = run.to_path_buf();
            std::thread::spawn(move || feed(output, &run, || true));
            feeder
        });
        let run = run.to_path_buf();
        let mixer = Mixer::start(move |line| {
            let _ = feed(line.as_bytes(), &run, || true);
        });
        OwnData { _feeder: feeder, mixer }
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
