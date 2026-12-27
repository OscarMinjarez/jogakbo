//! The dock: puts the tiles together into one image, and lets them be touched, moved and
//! stretched.
mod canvas;
mod custom;
mod gestures;
mod layout;
mod menu;
mod simulate;

#[cfg(target_os = "linux")]
pub use canvas::to_bytes;
pub use canvas::Output;
#[cfg(target_os = "linux")]
pub use simulate::print_layout;
pub use simulate::{simulate, states};

use crate::config::Config;
use crate::graphics::{font, Font, Grid, Image, BLACK, MARGIN, ORANGE, WHITE};
use crate::input::Command;
use crate::tiles::custom::{names, Launch};
use crate::tiles::{claude, Custom, Messages, Mic, Music, Pc, Pet, Volume, Weather, REACTION_STEPS};
use canvas::Canvas;
use gestures::Gestures;
use layout::{Cell, Layout, Place, Tile};
use menu::Menu;
use std::io;
use std::path::{Path, PathBuf};

/// Every this many steps, everything is sent again.
const REFRESH_STEPS: i32 = 100;
/// How long, and how thick, the border of a tile that was touched is.
const PRESSED_STEPS: i32 = 3;
const PRESSED_BORDER: i32 = 4;
const LAST_STEP: i32 = 1_000_000_000;

pub struct Dock {
    /// Folder where the data arrives.
    run: PathBuf,
    pub grid: Grid,
    layout: Layout,
    canvas: Canvas,
    font: Font,
    music: Music,
    weather: Weather,
    messages: Messages,
    pc: Pc,
    pet: Pet,
    volume: Volume,
    mic: Mic,
    /// The tiles made by the person.
    pub custom: Custom,
    /// Whether there is somebody to run the scripts of those tiles.
    pub can_run_scripts: bool,
    /// What is seen instead of the tiles, if it is open.
    menu: Option<Menu>,
    /// Steps of the animations; that of Claude starts again when its state changes.
    step: i32,
    claude_step: i32,
    activity: Option<claude::Activity>,
    gestures: Gestures,
    /// Tiles that were touched, and in which step.
    pokes: Vec<(Tile, i32)>,
    /// Everything has to be drawn, also what does not change in this step.
    is_stale: bool,
    /// A line above the tiles.
    pub notice: Option<String>,
    /// What the PC has to do.
    pub commands: Vec<Command>,
    /// What the tiles of the person have to do.
    pub launches: Vec<Launch>,
    /// The new places of the tiles, to be saved in jogakbo.conf.
    pub new_places: Option<Vec<(&'static str, String)>>,
    /// It was chosen to have this many columns and rows, or as many as fit: it needs another dock.
    pub new_grid: Option<Option<(usize, usize)>>,
}

impl Dock {
    /// run: folder where the data arrives. tiles: that of the tiles made by the person.
    /// Without an output, the image stays in memory and nothing is said about the configuration.
    pub fn new(
        (run, tiles): (&Path, &Path),
        width: usize,
        height: usize,
        output: Option<Box<dyn Output>>,
        config: &Config,
    ) -> Dock {
        let grid = Grid::new(width, height);
        let own: Vec<Tile> = names(tiles).iter().map(|name| Tile::custom(name)).collect();
        Dock {
            run: run.into(),
            layout: Layout::from_config(config, &own, &grid, output.is_some()),
            canvas: Canvas::new(&grid, output),
            grid,
            font: font::small(),
            music: Music::with_lyrics(config.get("lyrics") == Some("yes")),
            weather: Weather::new(),
            messages: Messages::new(),
            pc: Pc::new(),
            pet: Pet::new(),
            volume: Volume::new(),
            mic: Mic::new(),
            custom: Custom::new(tiles),
            can_run_scripts: false,
            menu: None,
            step: 0,
            claude_step: 0,
            activity: None,
            gestures: Gestures::default(),
            pokes: vec![],
            is_stale: false,
            notice: None,
            commands: vec![],
            launches: vec![],
            new_places: None,
            new_grid: None,
        }
    }

    pub fn image(&self) -> &Image {
        &self.canvas.shown
    }

    /// Takes one step of the animations and draws what changed.
    pub fn paint(&mut self, now: f64) -> io::Result<()> {
        self.load(now);
        self.update_gestures(now);
        let everything = self.step % REFRESH_STEPS == 0;
        if self.menu.is_some() {
            self.show_menu(now, everything)?;
        } else {
            self.draw_all(now, true);
            self.canvas.show(self.gestures.overlay(&self.grid, &self.layout), everything)?;
        }
        self.step = (self.step + 1) % LAST_STEP;
        Ok(())
    }

    /// Between steps, only what a finger can change, to follow it without delay.
    pub fn paint_touched(&mut self, now: f64) -> io::Result<()> {
        if self.menu.is_some() {
            return self.show_menu(now, false);
        }
        if self.is_stale {
            self.draw_all(now, false);
        } else {
            self.draw_volume();
        }
        self.canvas.show(self.gestures.overlay(&self.grid, &self.layout), false)
    }

    fn load(&mut self, now: f64) {
        self.music.load(&self.run, now);
        self.weather.load(&self.run);
        self.messages.load(&self.run);
        self.pc.load(&self.run);
        self.volume.load(&self.run, now);
        self.mic.load(&self.run, now);
        self.reload_custom();
        self.custom.load(&self.run);
    }

    fn draw_all(&mut self, now: f64, advance: bool) {
        self.draw_claude(now, advance);
        self.draw_others(now);
        self.draw_notice();
        self.draw_volume();
        self.draw_mic();
        self.draw_custom(now);
        self.draw_empty();
        self.is_stale = false;
    }

    fn draw_claude(&mut self, now: f64, advance: bool) {
        let activity = claude::current(&self.run, now);
        if !self.activity.as_ref().is_some_and(|before| activity.continues(before)) {
            self.claude_step = 1;
        }
        let poked = self.poked(Tile::Claude);
        // asleep, it moves slowly
        let is_quiet = activity.state.is_asleep() && self.step % 3 != 0 && self.claude_step != 1;
        if is_quiet && poked.is_none() && !self.is_stale {
            return;
        }
        if let Some(place) = self.layout.place(Tile::Claude) {
            let image = claude::render(&self.font, place.span, &activity, self.claude_step, poked);
            self.draw(Tile::Claude, image);
        }
        self.activity = Some(activity);
        if advance {
            self.claude_step = (self.claude_step + 1) % LAST_STEP;
        }
    }

    fn draw_others(&mut self, now: f64) {
        let step = self.step;
        if let Some(place) = self.layout.place(Tile::Music) {
            let image = self.music.render(place.span, step, now);
            self.draw(Tile::Music, image);
        }
        if let Some(place) = self.layout.place(Tile::Weather) {
            let poked = self.poked(Tile::Weather);
            if step % 2 == 0 || poked.is_some() || self.is_stale {
                self.draw(Tile::Weather, self.weather.render(place.span, step / 2, now, poked));
            }
        }
        if let Some(place) = self.layout.place(Tile::Messages) {
            self.draw(Tile::Messages, self.messages.render(place.span, step, now));
        }
        if let Some(place) = self.layout.place(Tile::Pc) {
            self.draw(Tile::Pc, self.pc.render(place.span, now));
        }
        if let Some(place) = self.layout.place(Tile::Pet) {
            let poked = self.poked(Tile::Pet);
            let step = if self.is_stale && !self.music.is_playing() { step / 2 * 2 } else { step };
            let surroundings = (&self.music, &self.weather, &self.pc);
            if let Some(image) = self.pet.render(place.span, step, now, surroundings, poked) {
                self.draw(Tile::Pet, image);
            }
        }
    }

    /// In the margin above the tiles, on the right.
    fn draw_notice(&mut self) {
        let Some(notice) = &self.notice else { return };
        let width = self.grid.width - 2 * self.grid.margin_x;
        let line = self.font.line(&self.font.cut(notice, width), MARGIN, ORANGE, BLACK);
        let x = self.grid.margin_x + width - line.width;
        self.canvas.paste(&line, x, self.grid.margin_y - MARGIN);
    }

    fn draw_volume(&mut self) {
        let Some(place) = self.layout.place(Tile::Volume) else { return };
        match self.volume.render(place.span) {
            Some(image) => self.draw(Tile::Volume, image),
            None => self.canvas.clear_place(&self.grid, place), // the PC does not send it
        }
    }

    fn draw_mic(&mut self) {
        let Some(place) = self.layout.place(Tile::Mic) else { return };
        match self.mic.render(place.span, self.step) {
            Some(image) => self.draw(Tile::Mic, image),
            None => self.canvas.clear_place(&self.grid, place), // the PC does not send it
        }
    }

    /// Puts a tile in its place, or in the air if it is being moved.
    fn draw(&mut self, tile: Tile, mut image: Image) {
        let Some(place) = self.layout.place(tile) else { return };
        // these have no animation of their own: a border says that they were touched
        let is_pressed = self.poked(tile).is_some_and(|steps| steps < PRESSED_STEPS);
        if is_pressed && matches!(tile, Tile::Messages | Tile::Pc | Tile::Mic) {
            let (width, height) = (image.width as i32, image.height as i32);
            image.frame(0, 0, width, height, PRESSED_BORDER, WHITE);
        }
        if let Some(image) = self.gestures.draw_carried(tile, image) {
            let (x, y) = position(&self.grid, place.cell);
            self.canvas.paste(&image, x, y);
        }
    }

    /// Steps since a tile was touched, while it still reacts.
    fn poked(&self, tile: Tile) -> Option<i32> {
        let (_, start) = self.pokes.iter().find(|(poked, _)| *poked == tile)?;
        Some(self.step - start).filter(|steps| (0..REACTION_STEPS).contains(steps))
    }

    fn poke(&mut self, tile: Tile) {
        self.pokes.retain(|(poked, _)| *poked != tile);
        self.pokes.push((tile, self.step));
        self.is_stale = true;
    }

    fn set_layout(&mut self, layout: Layout) {
        self.layout = layout;
        self.canvas.clear(&self.grid);
        self.is_stale = true;
    }
}

/// The value of "grid" in jogakbo.conf.
pub fn grid_to_config(count: Option<(usize, usize)>) -> (&'static str, String) {
    ("grid", count.map_or("auto".into(), |(columns, rows)| format!("{columns}x{rows}")))
}

/// Pixel where a cell starts.
fn position(grid: &Grid, cell: Cell) -> (usize, usize) {
    grid.position((cell.0, cell.1))
}

fn place_rect(grid: &Grid, place: Place) -> canvas::Rect {
    let (x, y) = position(grid, place.cell);
    canvas::Rect { x, y, width: place.span.width(), height: place.span.height() }
}
