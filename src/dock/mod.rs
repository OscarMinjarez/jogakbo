//! The dock: puts the tiles together into one image, and lets them be touched, moved and
//! stretched.
mod apps;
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
pub use simulate::{dances, simulate, states};

use crate::config::Config;
use crate::graphics::{font, theme, Font, Grid, Image, Span, MARGIN};
use crate::input::Command;
use crate::tiles::custom::{names, Start};
use crate::tiles::music::Favorites;
use crate::tiles::{claude, pet, Custom, Messages, Mic, Music, Pc, Pet, Volume, Weather, REACTION_STEPS};
use apps::AppsView;
use canvas::Canvas;
use gestures::Gestures;
use layout::{Cell, Layout, Place, Tile};
use menu::Menu;
use std::io;
use std::path::{Path, PathBuf};
use std::rc::Rc;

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
    font: Rc<Font>,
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
    /// The same with the programs of the PC.
    apps: Option<AppsView>,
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
    /// What the tiles of the person want to open or run, with their names.
    pub launches: Vec<(String, Start)>,
    /// Whether the lyrics go over the cover. Their tile is apart.
    has_lyrics: bool,
    /// Whether Apple Music is asked for the style of the songs, for the cat.
    searches_styles: bool,
    /// The name of the theme.
    theme: String,
    /// What has to be saved in jogakbo.conf.
    pub changes: Vec<(String, String)>,
    /// Those changes need another dock.
    pub is_outdated: bool,
}

impl Dock {
    /// run: folder where the data arrives. home: that of what the person makes.
    /// Without an output, the image stays in memory and nothing is said about the configuration.
    pub fn new(
        (run, home): (&Path, &Path),
        width: usize,
        height: usize,
        output: Option<Box<dyn Output>>,
        config: &Config,
    ) -> Dock {
        let grid = Grid::new(width, height);
        let custom = Custom::new(home);
        let has_lyrics = config.get("lyrics") == Some("yes");
        let searches_styles = config.get("style_search") == Some("yes");
        let remembers_songs = config.get("favorites") != Some("no");
        let favorites = if remembers_songs { Favorites::open(home) } else { Favorites::default() };
        let theme = config.get("theme").unwrap_or(theme::USUAL).to_string();
        // before anything is drawn
        theme::set(custom.kit.themes.find(&theme));
        let own: Vec<Tile> = names(home).iter().map(|name| Tile::custom(name)).collect();
        Dock {
            run: run.into(),
            layout: Layout::from_config(config, &own, &grid, output.is_some()),
            canvas: Canvas::new(&grid, output),
            grid,
            font: font::small(),
            music: Music::new()
                .with_lyrics_options(config.get("lyrics_backup") == Some("yes"), config.get("lyrics_offset"))
                .with_style_search(searches_styles)
                .with_favorites(favorites),
            weather: Weather::new(),
            messages: Messages::new(),
            pc: Pc::new(),
            pet: Pet::new(config),
            volume: Volume::new(),
            mic: Mic::new(),
            custom,
            can_run_scripts: false,
            menu: None,
            apps: None,
            step: 0,
            claude_step: 0,
            activity: None,
            gestures: Gestures::default(),
            pokes: vec![],
            is_stale: false,
            notice: None,
            commands: vec![],
            launches: vec![],
            has_lyrics,
            searches_styles,
            theme,
            changes: vec![],
            is_outdated: false,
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
        } else if self.apps.is_some() {
            self.show_apps(now, everything)?;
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
        if self.apps.is_some() {
            return self.show_apps(now, false);
        }
        if self.is_stale {
            self.draw_all(now, false);
        } else {
            self.draw_volume();
        }
        self.canvas.show(self.gestures.overlay(&self.grid, &self.layout), false)
    }

    /// Whether there is something to draw between two steps.
    pub fn is_dancing(&self) -> bool {
        self.menu.is_none() && self.apps.is_none() && self.music.is_playing()
    }

    /// How many seconds later it has to be drawn, if the cat dances with a pose for each beat.
    pub fn until_next_image(&self, now: f64) -> Option<f64> {
        self.layout.place(Tile::Pet)?;
        pet::until_next_image(self.music.signature(now)?)
    }

    /// Between steps, only what follows the music, to be on time with it.
    pub fn paint_dance(&mut self, now: f64) -> io::Result<()> {
        self.music.follow_rhythm(&self.run, now);
        self.pet.follow(&self.music, now);
        for tile in [Tile::Music, Tile::Pet] {
            let Some(place) = self.layout.place(tile) else { continue };
            let poked = self.poked(tile);
            if let Some(image) = self.render(tile, place.span, self.step, now, poked) {
                self.draw(tile, image);
            }
        }
        self.canvas.show(self.gestures.overlay(&self.grid, &self.layout), false)
    }

    /// Where the PC is.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub fn is_night(&self, now: f64) -> bool {
        !(7..22).contains(&self.pc.hour(now))
    }

    fn load(&mut self, now: f64) {
        self.music.load(&self.run, now);
        let has_tile = self.layout.place(Tile::Lyrics).is_some();
        self.music.follow_lyrics(self.has_lyrics, has_tile, now);
        if self.layout.place(Tile::Pet).is_some() {
            self.music.follow_style(now);
            self.music.follow_favorites(now);
        }
        self.music.follow_rhythm(&self.run, now);
        self.pet.follow(&self.music, now);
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
        for tile in [Tile::Music, Tile::Weather, Tile::Messages, Tile::Pc, Tile::Pet, Tile::Lyrics] {
            let Some(place) = self.layout.place(tile) else { continue };
            let poked = self.poked(tile);
            // these are slow: half of the steps are enough
            let is_slow = tile == Tile::Weather || tile == Tile::Pet && !self.music.is_playing();
            if is_slow && self.step % 2 != 0 && poked.is_none() && !self.is_stale {
                continue;
            }
            let step = if is_slow && poked.is_none() { self.step / 2 * 2 } else { self.step };
            if let Some(image) = self.render(tile, place.span, step, now, poked) {
                self.draw(tile, image);
            }
        }
    }

    /// How a tile looks. None if there is nothing to show in it.
    fn render(&mut self, tile: Tile, span: Span, step: i32, now: f64, poked: Option<i32>) -> Option<Image> {
        Some(match tile {
            Tile::Music => self.music.render(span, now),
            Tile::Claude => {
                let activity = claude::current(&self.run, now);
                claude::render(&self.font, span, &activity, step + 1, poked)
            }
            Tile::Weather => self.weather.render(span, step / 2, now, poked),
            Tile::Messages => self.messages.render(span, step, now),
            Tile::Pc => self.pc.render(span, now),
            Tile::Pet => {
                return self.pet.render(span, step, now, (&self.music, &self.weather, &self.pc), poked)
            }
            Tile::Lyrics => self.music.render_lyrics(span, now),
            Tile::Volume => return self.volume.render(span),
            Tile::Mic => return self.mic.render(span),
            Tile::Custom(_) => {
                let definition = tile.custom_name().and_then(|name| self.custom.find(name)).cloned()?;
                self.custom.render(span, step, now, &definition, &self.pc)
            }
        })
    }

    /// In the margin above the tiles, on the right.
    fn draw_notice(&mut self) {
        let Some(notice) = &self.notice else { return };
        let width = self.grid.width - 2 * self.grid.margin_x;
        let line = self.font.line(&self.font.cut(notice, width), MARGIN, theme().accent, theme().page);
        let x = self.grid.margin_x + width - line.width;
        self.canvas.paste(&line, x, self.grid.margin_y - MARGIN);
    }

    fn draw_volume(&mut self) {
        self.draw_if_sent(Tile::Volume);
    }

    fn draw_mic(&mut self) {
        self.draw_if_sent(Tile::Mic);
    }

    /// Those that are only there if the PC sends something.
    fn draw_if_sent(&mut self, tile: Tile) {
        let Some(place) = self.layout.place(tile) else { return };
        match self.render(tile, place.span, self.step, 0.0, None) {
            Some(image) => self.draw(tile, image),
            None => self.canvas.clear_place(&self.grid, place),
        }
    }

    /// Puts a tile in its place, or in the air if it is being moved.
    fn draw(&mut self, tile: Tile, mut image: Image) {
        let Some(place) = self.layout.place(tile) else { return };
        // these have no animation of their own: a border says that they were touched
        let is_pressed = self.poked(tile).is_some_and(|steps| steps < PRESSED_STEPS);
        if is_pressed && matches!(tile, Tile::Messages | Tile::Mic) {
            let (width, height) = (image.width as i32, image.height as i32);
            image.outline(0, 0, width, height, PRESSED_BORDER, theme().bright);
        }
        image.round(theme().corners, theme().page);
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

    /// While it dances, it is a game: to touch it with the beat.
    /// since: when the finger arrived.
    fn touch_pet(&mut self, since: f64, now: f64) {
        self.music.follow_rhythm(&self.run, now);
        let mut moment = self.music.moment(now);
        moment.beats -= (now - since) / moment.seconds_per_beat;
        if self.music.is_playing() && self.pet.tap(&moment, now) {
            self.pokes.retain(|(poked, _)| *poked != Tile::Pet);
            self.is_stale = true;
        } else {
            self.poke(Tile::Pet);
        }
    }

    fn set_layout(&mut self, layout: Layout) {
        self.layout = layout;
        self.canvas.clear(&self.grid);
        self.is_stale = true;
    }
}

/// Pixel where a cell starts.
fn position(grid: &Grid, cell: Cell) -> (usize, usize) {
    grid.position((cell.0, cell.1))
}

fn place_rect(grid: &Grid, place: Place) -> canvas::Rect {
    let (x, y) = position(grid, place.cell);
    canvas::Rect { x, y, width: place.span.width(), height: place.span.height() }
}
