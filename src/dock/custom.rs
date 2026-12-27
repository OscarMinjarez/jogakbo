//! Adding, changing and removing tiles from the dock itself.
use super::layout::{Cell, Tile};
use super::menu::{draw_plus, Choice, Menu, Outcome};
use super::Dock;
use crate::graphics::{Image, Span, BACKGROUND, EMPTY, TILE_HEIGHT, TILE_WIDTH};
use crate::input::Command;
use crate::input::Input;
use crate::lang::{fill, tr};
use crate::tiles::claude;
use crate::tiles::custom::{Action, Definition, Job, Source};

const RELOAD_STEPS: i32 = 10;
const USUAL_MINUTES: u32 = 25;
const USUAL_FOLDER: &str = if cfg!(windows) { "C:\\" } else { "/" };

impl Dock {
    /// Whether the letters are for the menu.
    pub fn is_writing(&self) -> bool {
        self.menu.is_some()
    }

    /// The scripts of the tiles that are shown.
    pub fn jobs(&self) -> Vec<Job> {
        self.layout.tiles().filter_map(|(tile, _)| self.custom.job(tile.custom_name()?)).collect()
    }

    /// The files of the tiles may have been changed by hand.
    pub(super) fn reload_custom(&mut self) {
        if self.step % RELOAD_STEPS != 0 || self.menu.is_some() || !self.gestures.is_idle() {
            return;
        }
        let before = self.custom_tiles();
        if !self.custom.reload() {
            return;
        }
        let now = self.custom_tiles();
        let mut layout = self.layout.clone();
        for tile in before.iter().filter(|tile| !now.contains(tile)) {
            layout.remove(*tile);
        }
        for tile in now.iter().filter(|tile| !before.contains(tile)) {
            layout.add(*tile, &self.grid);
        }
        self.set_layout(layout);
    }

    fn custom_tiles(&self) -> Vec<Tile> {
        self.custom.definitions().iter().map(|definition| Tile::custom(&definition.name)).collect()
    }

    pub(super) fn tap_custom(&mut self, tile: Tile, now: f64) {
        self.is_stale = true;
        let Some(launch) = tile.custom_name().and_then(|name| self.custom.tap(name, self.step, now)) else {
            return;
        };
        match launch.action {
            Action::Music(what) => {
                self.commands.push(Command::Media(what));
                self.finish(&launch.name, true);
            }
            _ if self.can_run_scripts => self.launches.push(launch),
            _ => self.finish(&launch.name, false),
        }
    }

    /// What a tile did has ended, well or not.
    pub fn finish(&mut self, name: &str, is_good: bool) {
        self.custom.finish(name, is_good, self.step);
        self.is_stale = true;
    }

    pub(super) fn draw_custom(&mut self, now: f64) {
        self.custom.held = self.gestures.waiting().and_then(Tile::custom_name);
        let tiles: Vec<_> = self.layout.tiles().filter(|(tile, _)| tile.custom_name().is_some()).collect();
        for (tile, place) in tiles {
            let definition = tile.custom_name().and_then(|name| self.custom.find(name)).cloned();
            if let Some(definition) = definition {
                let image = self.custom.render(place.span, self.step, now, &definition, &self.pc);
                self.draw(tile, image);
            }
        }
    }

    /// The empty places say that something can go there.
    pub(super) fn draw_empty(&mut self) {
        let mut image = Image::new(TILE_WIDTH, TILE_HEIGHT, EMPTY);
        draw_plus(&mut image);
        for (column, row) in (0..self.grid.columns).flat_map(|x| (0..self.grid.rows).map(move |y| (x, y))) {
            if self.layout.is_free(Cell(column, row)) {
                let (x, y) = self.grid.position((column, row));
                self.canvas.paste(&image, x, y);
            }
        }
    }

    /// The menu instead of the tiles.
    pub(super) fn show_menu(&mut self, now: f64, everything: bool) -> std::io::Result<()> {
        let Some(menu) = &self.menu else { return Ok(()) };
        let edited = menu.edited().cloned();
        let choices = menu.visible_choices(&self.grid);
        let previews = choices.iter().map(|choice| match choice {
            Choice::Show(tile, _) => self.preview(*tile, now),
            Choice::New(definition) => self.preview_custom(definition, now),
            Choice::Image(name) => self.custom.preview_image(name.as_deref(), self.step),
            Choice::Size => Menu::size(self.grid.columns, self.grid.rows).picture(),
        });
        let previews = previews.collect();
        let edited = edited.map(|definition| self.preview_custom(&definition, now));
        let Some(menu) = &self.menu else { return Ok(()) };
        // on the screen of a device, nobody has a keyboard
        let image = menu.draw(&self.grid, previews, edited, self.can_run_scripts);
        self.canvas.cover(image, everything)
    }

    fn preview_custom(&mut self, definition: &Definition, now: f64) -> Image {
        self.custom.render(Span::new(1, 1), self.step, now, definition, &self.pc)
    }

    /// How a tile that is not shown would look now, in the smallest size.
    fn preview(&mut self, tile: Tile, now: f64) -> Image {
        let (span, step) = (Span::new(1, 1), self.step);
        let image = match tile {
            Tile::Music => Some(self.music.render(span, step, now)),
            Tile::Claude => {
                let activity = claude::current(&self.run, now);
                Some(claude::render(&self.font, span, &activity, step + 1, None))
            }
            Tile::Weather => Some(self.weather.render(span, step / 2, now, None)),
            Tile::Messages => Some(self.messages.render(span, step, now)),
            Tile::Pc => Some(self.pc.render(span, now)),
            Tile::Pet => {
                // on an odd step it may not draw itself
                let surroundings = (&self.music, &self.weather, &self.pc);
                self.pet.render(span, step / 2 * 2, now, surroundings, None)
            }
            Tile::Volume => self.volume.render(span),
            Tile::Mic => self.mic.render(span, step),
            Tile::Custom(_) => {
                let definition = tile.custom_name().and_then(|name| self.custom.find(name)).cloned();
                definition.map(|definition| self.preview_custom(&definition, now))
            }
        };
        image.unwrap_or_else(|| Image::new(TILE_WIDTH, TILE_HEIGHT, BACKGROUND))
    }

    /// Asks what goes in an empty place.
    pub(super) fn open_menu(&mut self, cell: Cell) {
        let hidden = Tile::ALL.into_iter().chain(self.custom_tiles());
        let hidden = hidden.filter(|&tile| self.layout.place(tile).is_none());
        let mut choices: Vec<Choice> = hidden.map(|tile| Choice::Show(tile, self.tile_title(tile))).collect();
        let mut new = vec![Source::Clock, Source::Timer(USUAL_MINUTES), Source::Disk(USUAL_FOLDER.into())];
        if self.can_run_scripts {
            new.extend([Source::Button, Source::Script(String::new())]);
        }
        choices.extend(new.into_iter().map(|source| Choice::New(self.custom.draft(source))));
        choices.push(Choice::Size);
        self.menu = Some(Menu::choose(cell, choices));
    }

    pub(super) fn ask_size(&mut self) {
        self.menu = Some(Menu::size(self.grid.columns, self.grid.rows));
    }

    pub(super) fn edit(&mut self, tile: Tile) {
        if let Some(definition) = tile.custom_name().and_then(|name| self.custom.find(name)) {
            self.menu = Some(Menu::edit(None, definition.clone(), self.can_run_scripts));
        }
    }

    fn tile_title(&self, tile: Tile) -> String {
        let title = match tile {
            Tile::Music => tr("Music"),
            Tile::Claude => "Claude",
            Tile::Weather => tr("Weather"),
            Tile::Messages => tr("Messages"),
            Tile::Pc => "PC",
            Tile::Pet => tr("Pet"),
            Tile::Volume => tr("Volume"),
            Tile::Mic => tr("Microphone"),
            Tile::Custom(name) => {
                let definition = tile.custom_name().and_then(|name| self.custom.find(name));
                return definition.map_or(name, |definition| &definition.title).to_string();
            }
        };
        title.into()
    }

    pub(super) fn input_menu(&mut self, input: Input, now: f64) {
        let Some(menu) = &mut self.menu else { return };
        let Some(outcome) = menu.input(input, &self.grid) else { return };
        let cell = menu.cell;
        match outcome {
            // from a new one, back to the gallery
            Outcome::Close => match cell.filter(|_| menu.edited().is_some()) {
                Some(cell) => self.open_menu(cell),
                None => self.close_menu(),
            },
            Outcome::AskSize => self.ask_size(),
            Outcome::Size(size) => {
                self.close_menu();
                self.new_grid = Some(size);
            }
            Outcome::Show(tile) => self.show_tile(tile, cell, now),
            // it cannot work until it has a command
            Outcome::Create(definition)
                if matches!(definition.source, Source::Script(_) | Source::Button) =>
            {
                self.menu = Some(Menu::edit(cell, definition, self.can_run_scripts));
            }
            Outcome::AskImage => {
                menu.choose_image(self.custom.image_names(), images_hint(self.custom.images_dir()));
            }
            Outcome::Import(path) => match self.custom.import_image(&path) {
                Ok(name) => menu.add_image(name),
                Err(e) => self.show_error(e),
            },
            // the rest already do: their options can wait
            Outcome::Create(definition) | Outcome::Save(definition) => match self.custom.save(&definition) {
                Ok(()) => self.show_tile(Tile::custom(&definition.name), cell, now),
                Err(e) => self.show_error(e),
            },
            Outcome::Delete(name) => match self.custom.delete(&name) {
                Ok(()) => {
                    self.close_menu();
                    self.remove(Tile::custom(&name));
                }
                Err(e) => self.show_error(e),
            },
        }
    }

    fn show_error(&mut self, error: std::io::Error) {
        if let Some(menu) = &mut self.menu {
            menu.error = Some(fill("Cannot save: {}", &[&error]));
        }
    }

    fn close_menu(&mut self) {
        self.menu = None;
        self.set_layout(self.layout.clone());
    }

    /// Leaves it selected, so that its size and its options are at hand.
    /// cell: None if it already has a place.
    fn show_tile(&mut self, tile: Tile, cell: Option<Cell>, now: f64) {
        self.close_menu();
        let Some(cell) = cell else { return };
        let mut layout = self.layout.clone();
        if layout.add_at(tile, cell, &self.grid) {
            self.set_layout(layout);
            self.new_places = Some(self.layout.to_config());
            self.select(tile, now);
        }
    }

    /// Takes a tile off the dock. If the person made it, its file stays.
    pub(super) fn remove(&mut self, tile: Tile) {
        let mut layout = self.layout.clone();
        layout.remove(tile);
        self.set_layout(layout);
        let mut places = self.layout.to_config();
        places.push((tile.name(), "no".into()));
        self.new_places = Some(places);
    }
}

fn images_hint(dir: &std::path::Path) -> String {
    let dir = dir.display().to_string();
    let home = std::env::var("HOME").ok().filter(|home| !home.is_empty());
    let short = home.and_then(|home| Some(format!("~{}", dir.strip_prefix(&home)?)));
    fill("Drop a PNG here, or copy it to {}", &[&short.unwrap_or(dir)])
}
