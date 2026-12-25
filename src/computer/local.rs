//! The dock of this same computer, in a terminal: without a tablet and without SSH.
use super::{run_dir, user_config, user_dir};
use crate::config::{self, Config};
use crate::dock::Dock;
use crate::graphics::{Grid, Pixel};
use crate::input::{Command, Input};
use crate::terminal::{Size, Source};
use crate::tiles::seconds;
use crate::update::Checker;
use crate::RUN;
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use std::{env, fs, io};

/// The largest dock: 7x4 tiles.
const MAX_SIZE: Size = (1280, 800);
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
    is_new: bool,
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
            is_new: false,
            last_step: 0.0,
            #[cfg(any(windows, target_os = "linux"))]
            data: (run != Path::new(RUN)).then(|| OwnData::start(&run)),
            _mark: Mark::new(&user_dir()),
            run,
        })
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
    Ok(())
}

impl Source for Local {
    fn grid(&mut self, (columns, rows): Size, (cell_width, cell_height): Size) -> Option<Grid> {
        let width = (columns * cell_width).min(MAX_SIZE.0);
        let height = (rows.saturating_sub(1) * cell_height).saturating_sub(SPARE_ROWS).min(MAX_SIZE.1);
        let grid = Grid::new(width, height);
        if grid.columns == 0 || grid.rows == 0 {
            self.dock = None;
            return None;
        }
        if self.dock.as_ref().is_none_or(|dock| dock.grid != grid) {
            self.dock = Some(Dock::new(&self.run, width, height, None, &self.config));
            self.is_new = true;
            self.last_step = 0.0;
        }
        Some(grid)
    }

    fn load(&mut self) -> Option<(Vec<Pixel>, bool)> {
        let dock = self.dock.as_mut()?;
        let now = seconds(SystemTime::now());
        if (0.0..STEP_SECONDS).contains(&(now - self.last_step)) {
            dock.paint_touched(now).ok()?;
        } else {
            self.last_step = now;
            dock.notice = self.updates.notice();
            dock.paint(now).ok()?;
        }
        Some((dock.image().pixels.clone(), std::mem::take(&mut self.is_new)))
    }

    fn notice(&self) -> Option<String> {
        self.updates.notice()
    }

    fn input(&mut self, input: Input) {
        let Some(dock) = &mut self.dock else { return };
        dock.input(input, seconds(SystemTime::now()));
        let commands = std::mem::take(&mut dock.commands);
        if let Some(places) = dock.new_places.take() {
            let _ = config::save(&user_config(), &places);
            for (tile, place) in &places {
                self.config.set(tile, place);
            }
        }
        for command in commands {
            self.obey(command);
        }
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
