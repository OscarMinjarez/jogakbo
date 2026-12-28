//! Adding, changing and removing tiles from the dock itself.
use super::layout::{Cell, Tile};
use super::menu::{draw_plus, Card, Choice, Look, Menu, Outcome, SizeForm};
use super::Dock;
use crate::graphics::{theme, Image, Span, TILE_HEIGHT, TILE_WIDTH};
use crate::input::{Command, Input};
use crate::lang::{fill, tr};
use crate::tiles::custom::setting::Gallery;
use crate::tiles::custom::{Definition, Effect, Job, ICON};
use crate::tiles::Custom;
use std::rc::Rc;

const RELOAD_STEPS: i32 = 10;

impl Dock {
    /// Whether the letters are for the menu.
    pub fn is_writing(&self) -> bool {
        self.menu.is_some()
    }

    /// The tiles of the person of the dock from before: what was happening to them goes on.
    pub fn keep(&mut self, mut custom: Custom) {
        custom.renew();
        custom.reload();
        self.custom = custom;
        // the one of these themes, to notice when it changes
        theme::set(self.custom.kit.themes.find(&self.theme));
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
        // so does a theme that is being written
        let theme = self.custom.kit.themes.find(&self.theme);
        self.is_outdated |= !Rc::ptr_eq(&theme, &crate::graphics::theme());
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
        let Some(name) = tile.custom_name() else { return };
        let effect = self.custom.tap(name, self.step, now);
        self.perform(name, effect, now);
    }

    /// An action of a tile has ended, well or not: the next one starts.
    pub fn finish(&mut self, name: &str, is_good: bool, now: f64) {
        self.is_stale = true;
        let next = self.custom.finish(name, is_good, self.step);
        self.perform(name, next, now);
    }

    /// Does what a tile asks for, one thing after another, until one takes some time.
    fn perform(&mut self, name: &str, mut effect: Option<Effect>, now: f64) {
        while let Some(current) = effect {
            let is_good = match current {
                Effect::Start(start) if self.can_run_scripts => {
                    self.launches.push((name.into(), start));
                    return;
                }
                Effect::Start(_) => false,
                Effect::Media(what) => self.send(Some(Command::Media(what))),
                Effect::Volume(change) => {
                    let command = self.volume.change(change, now);
                    self.send(command)
                }
                Effect::Microphone => self.send(self.mic.tap()),
                Effect::Theme(theme) => self.set_theme(theme),
            };
            effect = self.custom.finish(name, is_good, self.step);
        }
    }

    /// False if the PC does not say how it is now.
    fn send(&mut self, command: Option<Command>) -> bool {
        let is_possible = command.is_some();
        self.commands.extend(command);
        is_possible
    }

    /// Without a name, the one that follows. False if there is no such theme.
    fn set_theme(&mut self, name: String) -> bool {
        let all = self.custom.kit.themes.all();
        let current = all.iter().position(|(other, _)| *other == self.theme).unwrap_or(0);
        let name = if name.is_empty() { all[(current + 1) % all.len()].0.clone() } else { name };
        let is_known = all.iter().any(|(other, _)| *other == name);
        if is_known {
            self.change("theme", name);
        }
        is_known
    }

    /// Shows or hides those over the cover; their tile stays as it is.
    pub(super) fn change_lyrics(&mut self) {
        self.change("lyrics", if self.has_lyrics { "no" } else { "yes" }.into());
    }

    /// Something of jogakbo.conf that needs another dock.
    fn change(&mut self, name: &str, value: String) {
        self.changes.push((name.into(), value));
        self.is_outdated = true;
    }

    pub(super) fn save_places(&mut self) {
        let places = self.layout.to_config().into_iter();
        self.changes.extend(places.map(|(tile, place)| (tile.to_string(), place)));
    }

    pub(super) fn draw_custom(&mut self, now: f64) {
        self.custom.held = self.gestures.waiting().and_then(Tile::custom_name);
        let tiles: Vec<_> = self.layout.tiles().filter(|(tile, _)| tile.custom_name().is_some()).collect();
        for (tile, place) in tiles {
            if let Some(image) = self.render(tile, place.span, self.step, now, None) {
                self.draw(tile, image);
            }
        }
    }

    /// The empty places say that something can go there.
    pub(super) fn draw_empty(&mut self) {
        let mut image = Image::new(TILE_WIDTH, TILE_HEIGHT, theme().empty);
        image.round(theme().corners, theme().page);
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
        let previews = choices.iter().map(|choice| self.preview(choice, now));
        let previews = previews.collect();
        let edited = edited.map(|definition| {
            let mut image = self.preview_custom(&definition, now);
            image.round(theme().corners, theme().page);
            image
        });
        let Some(menu) = &self.menu else { return Ok(()) };
        // on the screen of a device, nobody has a keyboard
        let image = menu.draw(&self.grid, previews, edited, self.can_run_scripts);
        self.canvas.cover(image, everything)
    }

    fn preview_custom(&mut self, definition: &Definition, now: f64) -> Image {
        self.custom.render(Span::new(1, 1), self.step, now, definition, &self.pc)
    }

    /// What is seen in a card.
    fn preview(&mut self, choice: &Choice, now: f64) -> Image {
        let themes = self.custom.kit.themes.clone();
        let sample = |name: &str| theme::with(themes.find(name), theme::sample);
        let image = match choice {
            // on an odd step, some do not draw themselves
            Choice::Show(tile, _) => self.render(*tile, Span::new(1, 1), self.step / 2 * 2, now, None),
            Choice::New(definition, _) => return self.preview_custom(definition, now),
            Choice::Dock => Some(self.dock_menu().picture()),
            Choice::NewTheme => Some(sample(&self.theme)),
            Choice::EditTheme(name) => Some(sample(name)),
            Choice::Value(card) | Choice::Theme(card) => match &card.look {
                Look::Nothing => None,
                Look::Image(name) => Some(self.custom.preview_image(name, self.step)),
                Look::Theme(name) => Some(sample(name)),
            },
        };
        image.unwrap_or_else(|| Image::new(TILE_WIDTH, TILE_HEIGHT, theme().background))
    }

    /// Asks what goes in an empty place.
    pub(super) fn open_menu(&mut self, cell: Cell) {
        let hidden = Tile::ALL.into_iter().chain(self.custom_tiles());
        let hidden = hidden.filter(|&tile| self.layout.place(tile).is_none());
        let mut choices: Vec<Choice> = hidden.map(|tile| Choice::Show(tile, self.tile_title(tile))).collect();
        let drafts = self.custom.drafts(self.can_run_scripts).into_iter();
        choices.extend(drafts.map(|draft| {
            let title = self.custom.title(&draft);
            Choice::New(draft, title)
        }));
        choices.push(Choice::Dock);
        self.menu = Some(Menu::choose(cell, choices));
    }

    /// The options of the whole dock.
    pub(super) fn ask_dock(&mut self) {
        self.menu = Some(self.dock_menu());
    }

    fn dock_menu(&self) -> Menu {
        Menu::dock(SizeForm {
            columns: self.grid.columns,
            rows: self.grid.rows,
            has_lyrics: self.has_lyrics,
            searches_styles: self.searches_styles,
            saves_power: self.saves_power,
        })
    }

    pub(super) fn ask_theme(&mut self) {
        let themes = self.custom.kit.themes.clone();
        let mut choices: Vec<Choice> = self.theme_cards().into_iter().map(Choice::Theme).collect();
        if themes.is_of_the_person(&self.theme) {
            choices.push(Choice::EditTheme(self.theme.clone()));
        }
        choices.push(Choice::NewTheme);
        self.menu = Some(Menu::themes(choices, &self.theme));
    }

    fn theme_cards(&self) -> Vec<Card> {
        let themes = self.custom.kit.themes.all().into_iter();
        themes.map(|(name, label)| Card { look: Look::Theme(name.clone()), value: name, label }).collect()
    }

    /// What can be chosen for an option of a tile, and what is said below.
    fn gallery(&self, gallery: Gallery, none: String) -> (Vec<Card>, String) {
        let mut cards = vec![Card { value: String::new(), label: none, look: Look::Nothing }];
        let kit = &self.custom.kit;
        match gallery {
            Gallery::Images => {
                cards.extend(self.custom.image_names().into_iter().map(image_card));
                (cards, folder_hint("Drop a PNG here, or copy it to {}", self.custom.images_dir()))
            }
            Gallery::Actions => {
                cards.extend(kit.actions().iter().map(|action| {
                    let look = Look::Image(action.icon());
                    Card { value: action.id().into(), label: action.title(), look }
                }));
                (cards, folder_hint("You can add more in {}", kit.plugins_dir()))
            }
            Gallery::Themes => {
                cards.extend(self.theme_cards());
                (cards, String::new())
            }
        }
    }

    pub(super) fn edit(&mut self, tile: Tile) {
        if let Some(definition) = tile.custom_name().and_then(|name| self.custom.find(name)) {
            self.menu =
                Some(Menu::edit(None, definition.clone(), self.can_run_scripts, self.custom.kit.clone()));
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
            Tile::Lyrics => tr("Lyrics"),
            Tile::Custom(name) => {
                let definition = tile.custom_name().and_then(|name| self.custom.find(name));
                return definition.map_or(name.into(), |definition| self.custom.title(definition));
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
            Outcome::AskDock => self.ask_dock(),
            Outcome::Size(size) => {
                self.close_menu();
                self.change(
                    "grid",
                    size.map_or("auto".into(), |(columns, rows)| format!("{columns}x{rows}")),
                );
            }
            Outcome::Lyrics => {
                self.close_menu();
                self.change_lyrics();
            }
            Outcome::StyleSearch => {
                self.close_menu();
                self.change("style_search", if self.searches_styles { "no" } else { "yes" }.into());
            }
            Outcome::PowerSaving => {
                self.close_menu();
                let is_saving = self.saves_power == Some(true);
                self.change("power_saving", if is_saving { "no" } else { "yes" }.into());
            }
            Outcome::AskTheme => self.ask_theme(),
            Outcome::Theme(name) => {
                self.close_menu();
                self.set_theme(name);
            }
            Outcome::EditTheme(name) => {
                self.menu = Some(Menu::edit_theme(name, &self.theme, self.custom.kit.clone()));
            }
            Outcome::SaveTheme(Definition { name, values }) => {
                match self.custom.kit.themes.folder.save(&name, &values) {
                    Ok(()) => {
                        self.close_menu();
                        self.set_theme(name);
                    }
                    Err(e) => self.show_error(e),
                }
            }
            Outcome::DeleteTheme(name) => match self.custom.kit.themes.folder.delete(&name) {
                Ok(()) => {
                    self.close_menu();
                    self.change("theme", theme::USUAL.into());
                }
                Err(e) => self.show_error(e),
            },
            Outcome::Show(tile) => self.show_tile(tile, cell, now),
            // it cannot work until something is chosen
            Outcome::Create(definition) if self.needs_options(&definition) => {
                let kit = self.custom.kit.clone();
                self.menu = Some(Menu::edit(cell, definition, self.can_run_scripts, kit));
            }
            Outcome::Pick(gallery, none) => {
                let (cards, hint) = self.gallery(gallery, none);
                if let Some(menu) = &mut self.menu {
                    menu.open_gallery(cards, hint);
                }
            }
            Outcome::Import(path) => match self.custom.import_image(&path) {
                Ok(name) => {
                    if let Some(menu) = &mut self.menu {
                        menu.add_card(image_card(name));
                    }
                }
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

    fn needs_options(&self, definition: &Definition) -> bool {
        definition.source(&self.custom.kit).is_some_and(|source| source.needs_options())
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
            self.save_places();
            self.select(tile, now);
        }
    }

    /// Takes a tile off the dock. If the person made it, its file stays.
    pub(super) fn remove(&mut self, tile: Tile) {
        let mut layout = self.layout.clone();
        layout.remove(tile);
        self.set_layout(layout);
        self.save_places();
        self.changes.push((tile.name().into(), "no".into()));
    }
}

/// english: with a place for the folder.
fn folder_hint(english: &'static str, dir: &std::path::Path) -> String {
    let dir = dir.display().to_string();
    let home = std::env::var("HOME").ok().filter(|home| !home.is_empty());
    let short = home.and_then(|home| Some(format!("~{}", dir.strip_prefix(&home)?)));
    fill(english, &[&short.unwrap_or(dir)])
}

fn image_card(name: String) -> Card {
    let label = name.strip_prefix(ICON).unwrap_or(&name).to_string();
    Card { look: Look::Image(name.clone()), value: name, label }
}
