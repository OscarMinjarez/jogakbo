//! The full screen that opens when an empty place is touched: a gallery with what can go there, or
//! the options of a tile. It is used with a finger, the mouse or the keyboard.
mod draw;
mod editor;
mod form;
mod size;

pub use draw::{draw_cross, draw_grid, draw_pencil, draw_plus};

use super::canvas::Rect;
use super::layout::{Cell, Tile};
use crate::graphics::theme::COLOR_NAMES;
use crate::graphics::{theme, Grid, Image, GAP, TILE_HEIGHT, TILE_WIDTH};
use crate::input::{Input, Key};
use crate::lang::tr;
use crate::tiles::custom::setting::Gallery;
use crate::tiles::custom::{Definition, Kit};
use editor::{copy_of_theme, Editor};
use form::{Control, Form};
pub use size::SizeForm;
use std::path::PathBuf;
use std::rc::Rc;

const MARGIN: usize = 16;
const BUTTON: usize = 40;
const TOP: usize = MARGIN + BUTTON + 12;
/// For the line at the bottom that says what the keys do.
const HINT_HEIGHT: usize = 24;
const ROW_HEIGHT: usize = 44;
const ROW_STEP: usize = ROW_HEIGHT + 8;
/// With its name below.
const CARD_HEIGHT: usize = TILE_HEIGHT + 28;
const CARD_STEP: usize = CARD_HEIGHT + GAP;
const LIST_WIDTH: usize = 720;
/// The list is not made narrower than this to show the tile beside it.
const NARROW: usize = 420;

/// Something that can be chosen, with a card.
#[derive(Clone, PartialEq, Debug)]
pub enum Choice {
    /// A tile that exists but is not shown, and its title.
    Show(Tile, String),
    /// One that does not exist yet.
    New(Definition, String),
    /// The options of the whole dock.
    Dock,
    /// A value for one of the options of a tile.
    Value(Card),
    Theme(Card),
    /// To change a theme of the person, or to make one from the current one.
    EditTheme(String),
    NewTheme,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Card {
    /// Empty if it is to have none.
    pub value: String,
    pub label: String,
    pub look: Look,
}

/// What is seen in a card.
#[derive(Clone, PartialEq, Debug)]
pub enum Look {
    Nothing,
    Image(String),
    Theme(String),
}

/// What the dock has to do.
#[derive(PartialEq, Debug)]
pub enum Outcome {
    Close,
    Show(Tile),
    Create(Definition),
    Save(Definition),
    Delete(String),
    /// To show what can be chosen for the current option. The label is that of having none.
    Pick(Gallery, String),
    /// To copy an image that was dropped on the terminal.
    Import(PathBuf),
    /// To see the options of the whole dock.
    AskDock,
    /// Columns and rows, or as many as fit.
    Size(Option<(usize, usize)>),
    /// To show them, or to hide them.
    Lyrics,
    /// To ask Apple Music for the style of the songs, or not.
    StyleSearch,
    /// To let the screen go to sleep, or not.
    PowerSaving,
    AskTheme,
    Theme(String),
    EditTheme(Option<String>),
    /// The name and the values of a theme.
    SaveTheme(Definition),
    DeleteTheme(String),
}

pub struct Menu {
    /// The place that was touched. None if it is to change a tile that already has one.
    pub cell: Option<Cell>,
    screen: Screen,
    focus: usize,
    pressed: Option<Target>,
    pub error: Option<String>,
    /// While something is being chosen, the options where it goes.
    back: Option<Back>,
}

struct Back {
    form: Box<dyn Form>,
    focus: usize,
    /// A line at the bottom, instead of the keys.
    hint: String,
    /// A path that is being dropped: the terminal writes it.
    dropped: String,
}

enum Screen {
    Choose(&'static str, Vec<Choice>),
    Edit(Box<dyn Form>),
}

/// What can be touched.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Target {
    Close,
    PreviousPage,
    NextPage,
    /// A choice, or a row of the options.
    Item(usize),
    /// In a row: one of its values, or a step to the next or the previous one.
    Value(usize, usize),
    Step(usize, isize),
}

impl Menu {
    fn new(cell: Option<Cell>, screen: Screen, focus: usize) -> Menu {
        Menu { cell, screen, focus, pressed: None, error: None, back: None }
    }

    /// What can go in a cell.
    pub fn choose(cell: Cell, choices: Vec<Choice>) -> Menu {
        Menu::new(Some(cell), Screen::Choose(tr("What do you want here?"), choices), 0)
    }

    /// can_run: whether there is somebody to do what it asks for when it is touched.
    pub fn edit(cell: Option<Cell>, definition: Definition, can_run: bool, kit: Rc<Kit>) -> Menu {
        let editor = Editor::tile(definition, cell.is_some(), can_run, kit);
        let focus = editor.first_focus();
        Menu::new(cell, Screen::Edit(Box::new(editor)), focus)
    }

    /// The options of the whole dock.
    pub fn dock(form: SizeForm) -> Menu {
        Menu::new(None, Screen::Edit(Box::new(form)), 0)
    }

    /// current: the theme in use.
    pub fn themes(choices: Vec<Choice>, current: &str) -> Menu {
        let is_current = |choice: &Choice| matches!(choice, Choice::Theme(card) if card.value == current);
        let focus = choices.iter().position(is_current).unwrap_or(0);
        Menu::new(None, Screen::Choose(tr("Choose a theme"), choices), focus)
    }

    /// A theme of the person or, if it has no name yet, a copy of the current one.
    pub fn edit_theme(name: Option<String>, current: &str, kit: Rc<Kit>) -> Menu {
        let is_new = name.is_none();
        let theme = match name {
            Some(name) => Definition { values: kit.themes.values(&name).unwrap_or_default(), name },
            None => copy_of_theme(kit.themes.folder.free_name("theme"), &kit, current),
        };
        Menu::new(None, Screen::Edit(Box::new(Editor::theme(theme, is_new, kit))), 0)
    }

    /// Shows what can be chosen for the current option, over the rest of them.
    pub fn open_gallery(&mut self, cards: Vec<Card>, hint: String) {
        let Screen::Edit(form) = &self.screen else { return };
        let Some((gallery, current)) = form.gallery(self.focus) else { return };
        let title = match gallery {
            Gallery::Images => tr("Choose an image"),
            Gallery::Actions => tr("What does it do?"),
            Gallery::Themes => tr("Choose a theme"),
        };
        let focus = cards.iter().position(|card| card.value == current).unwrap_or(0);
        let screen = Screen::Choose(title, cards.into_iter().map(Choice::Value).collect());
        if let Screen::Edit(form) = std::mem::replace(&mut self.screen, screen) {
            self.back = Some(Back { form, focus: self.focus, hint, dropped: String::new() });
        }
        self.focus = focus;
        self.error = None;
    }

    /// One that was just copied, ready to be chosen.
    pub fn add_card(&mut self, new: Card) {
        let Screen::Choose(_, choices) = &mut self.screen else { return };
        let choice = Choice::Value(new);
        self.focus = choices.iter().position(|other| *other == choice).unwrap_or_else(|| {
            choices.insert(1, choice);
            1
        });
        self.error = None;
    }

    /// Back to the options, with another value or with the same one.
    fn close_gallery(&mut self, chosen: Option<&str>) {
        let Some(mut back) = self.back.take() else { return };
        self.error = None;
        if let Some(value) = chosen {
            back.form.set(back.focus, value);
        }
        self.focus = back.focus;
        self.screen = Screen::Edit(back.form);
    }

    /// Letter by letter, a path that is dropped on the terminal. Some once there is such an image.
    fn drop_letter(&mut self, letter: char) -> Option<Outcome> {
        const LONGEST: usize = 1000;
        let back = self.back.as_mut()?;
        if !matches!(back.form.gallery(back.focus), Some((Gallery::Images, _))) {
            return None;
        }
        let dropped = &mut back.dropped;
        if dropped.len() > LONGEST {
            dropped.clear();
        }
        dropped.push(letter);
        if !dropped.to_lowercase().ends_with(".png") {
            return None;
        }
        let text = dropped.trim_start_matches([' ', '\'', '"']);
        let text = text.strip_prefix("file://").unwrap_or(text);
        let text = if cfg!(windows) { text.into() } else { text.replace('\\', "") };
        let path = PathBuf::from(text);
        path.is_absolute().then(|| path.is_file()).filter(|is_file| *is_file)?;
        dropped.clear();
        Some(Outcome::Import(path))
    }

    /// What a form that is not of a tile shows.
    pub fn picture(&self) -> Image {
        let picture = match &self.screen {
            Screen::Edit(form) => form.picture(),
            Screen::Choose(..) => None,
        };
        picture.unwrap_or_else(|| Image::new(TILE_WIDTH, TILE_HEIGHT, theme().page))
    }

    /// The tile as it is now, to draw it beside its options.
    pub fn edited(&self) -> Option<&Definition> {
        match &self.screen {
            Screen::Choose(..) => None,
            Screen::Edit(form) => form.definition(),
        }
    }

    /// Those of the page that is seen, to draw them.
    pub fn visible_choices(&self, grid: &Grid) -> Vec<Choice> {
        match &self.screen {
            Screen::Choose(_, choices) => choices[self.page(grid)].to_vec(),
            Screen::Edit(_) => vec![],
        }
    }

    fn count(&self) -> usize {
        match &self.screen {
            Screen::Choose(_, choices) => choices.len(),
            Screen::Edit(form) => form.count(),
        }
    }

    /// Columns and rows of cards. None if they do not fit, or if there are none.
    fn cards(&self, grid: &Grid) -> Option<(usize, usize)> {
        let rows = (grid.height + GAP).saturating_sub(TOP) / CARD_STEP;
        (matches!(self.screen, Screen::Choose(..)) && rows > 0).then_some((grid.columns, rows))
    }

    fn capacity(&self, grid: &Grid) -> usize {
        match self.cards(grid) {
            Some((columns, rows)) => columns * rows,
            None => (grid.height.saturating_sub(TOP) / ROW_STEP).max(1),
        }
    }

    /// The items that are seen.
    fn page(&self, grid: &Grid) -> std::ops::Range<usize> {
        let capacity = self.capacity(grid);
        let first = self.focus / capacity * capacity;
        first..(first + capacity).min(self.count())
    }

    /// Left side and width of the list, and left side of the tile beside it if there is room.
    fn columns(&self, grid: &Grid) -> (usize, usize, Option<usize>) {
        const BESIDE: usize = 2 * MARGIN + TILE_WIDTH;
        let width = grid.width.saturating_sub(2 * MARGIN);
        if matches!(self.screen, Screen::Edit(_)) && width >= NARROW + BESIDE {
            let list = (width - BESIDE).min(LIST_WIDTH);
            let left = (grid.width - list - BESIDE) / 2;
            return (left, list, Some(left + list + 2 * MARGIN));
        }
        let list = width.min(LIST_WIDTH);
        ((grid.width - list) / 2, list, None)
    }

    /// Everything that can be touched and where it is. What is inside of something goes after it.
    fn targets(&self, grid: &Grid) -> Vec<(Target, Rect)> {
        let right = grid.width.saturating_sub(MARGIN);
        let button = |i: usize| {
            let x = right.saturating_sub((i + 1) * BUTTON + i * 8);
            Rect { x, y: MARGIN, width: BUTTON, height: BUTTON }
        };
        let mut targets = vec![(Target::Close, button(0))];
        if self.count() > self.capacity(grid) {
            targets.extend([(Target::NextPage, button(1)), (Target::PreviousPage, button(2))]);
        }
        let (left, width, _) = self.columns(grid);
        for (line, item) in self.page(grid).enumerate() {
            if let Some((columns, _)) = self.cards(grid) {
                let x = grid.position((line % columns, 0)).0;
                let y = TOP + line / columns * CARD_STEP;
                targets.push((Target::Item(item), Rect { x, y, width: TILE_WIDTH, height: CARD_HEIGHT }));
                continue;
            }
            let row = Rect { x: left, y: TOP + line * ROW_STEP, width, height: ROW_HEIGHT };
            targets.push((Target::Item(item), row));
            if let Screen::Edit(editor) = &self.screen {
                targets.extend(inside_row(item, &editor.control(item), &value_rect(&row)));
            }
        }
        targets
    }

    fn target_at(&self, (x, y): (i32, i32), grid: &Grid) -> Option<Target> {
        let (x, y) = (usize::try_from(x).ok()?, usize::try_from(y).ok()?);
        let is_inside = |rect: &Rect| {
            (rect.x..rect.x + rect.width).contains(&x) && (rect.y..rect.y + rect.height).contains(&y)
        };
        self.targets(grid).into_iter().rev().find(|(_, rect)| is_inside(rect)).map(|(target, _)| target)
    }

    pub fn input(&mut self, input: Input, grid: &Grid) -> Option<Outcome> {
        let outcome = self.attend(input, grid);
        if self.back.is_some() && outcome == Some(Outcome::Close) {
            self.close_gallery(None);
            return None;
        }
        outcome
    }

    fn attend(&mut self, input: Input, grid: &Grid) -> Option<Outcome> {
        match input {
            Input::Press(x, y) => {
                self.pressed = self.target_at((x, y), grid);
                if let Some(Target::Item(i) | Target::Value(i, _) | Target::Step(i, _)) = self.pressed {
                    self.set_focus(i);
                }
            }
            Input::Release(x, y) => {
                // only if the finger is still where it was pressed
                let target = self.target_at((x, y), grid);
                let target = self.pressed.take().filter(|pressed| Some(*pressed) == target)?;
                return self.touch(target, grid);
            }
            Input::Key(key) => return self.press_key(key, grid),
            Input::Char(letter) if self.back.is_some() => return self.drop_letter(letter),
            Input::Char(letter) => {
                if let Screen::Edit(editor) = &mut self.screen {
                    if editor.write(self.focus, letter) {
                        return None;
                    }
                }
                match letter {
                    ' ' => return self.activate(),
                    'q' | 'Q' => return Some(Outcome::Close),
                    _ => {}
                }
            }
            Input::Drag(..) | Input::Quit => {}
        }
        None
    }

    fn touch(&mut self, target: Target, grid: &Grid) -> Option<Outcome> {
        let capacity = self.capacity(grid);
        let (page, pages) = (self.focus / capacity, self.count().div_ceil(capacity).max(1));
        match target {
            Target::Close => return Some(Outcome::Close),
            Target::NextPage => self.set_focus((page + 1) % pages * capacity),
            Target::PreviousPage => self.set_focus((page + pages - 1) % pages * capacity),
            Target::Item(_) => {
                // a touch in a row with values does nothing: they have their own places
                let is_button = match &self.screen {
                    Screen::Choose(..) => true,
                    Screen::Edit(editor) => editor.is_button(self.focus),
                };
                return if is_button { self.activate() } else { None };
            }
            Target::Value(i, value) => {
                if let Screen::Edit(editor) = &mut self.screen {
                    editor.pick(i, value);
                }
            }
            Target::Step(i, step) => {
                if let Screen::Edit(editor) = &mut self.screen {
                    editor.adjust(i, step);
                }
            }
        }
        None
    }

    fn press_key(&mut self, key: Key, grid: &Grid) -> Option<Outcome> {
        let count = self.count();
        let columns = self.cards(grid).map_or(1, |(columns, _)| columns);
        match (key, &mut self.screen) {
            (Key::Escape, _) => return Some(Outcome::Close),
            (Key::Enter, _) => return self.activate(),
            (Key::Less, Screen::Edit(editor)) => {
                editor.adjust(self.focus, -1);
            }
            (Key::More, Screen::Edit(editor)) => {
                editor.adjust(self.focus, 1);
            }
            (Key::Erase, Screen::Edit(editor)) => editor.erase(self.focus),
            (Key::Less, _) => self.set_focus((self.focus + count - 1) % count),
            (Key::More, _) => self.set_focus((self.focus + 1) % count),
            // among cards, it stays where it is if there are no more rows
            (Key::Up, Screen::Choose(..)) => {
                self.set_focus(self.focus.checked_sub(columns).unwrap_or(self.focus))
            }
            (Key::Down, Screen::Choose(..)) if self.focus / columns < (count - 1) / columns => {
                self.set_focus((self.focus + columns).min(count - 1))
            }
            (Key::Up, Screen::Edit(_)) => self.set_focus((self.focus + count - 1) % count),
            (Key::Down, Screen::Edit(_)) => self.set_focus((self.focus + 1) % count),
            _ => {}
        }
        None
    }

    fn set_focus(&mut self, item: usize) {
        if item != self.focus {
            if let Screen::Edit(editor) = &mut self.screen {
                editor.leave();
            }
        }
        self.focus = item;
    }

    /// Enter, or a touch, in the current item.
    fn activate(&mut self) -> Option<Outcome> {
        let editor = match &mut self.screen {
            Screen::Choose(_, choices) => {
                return Some(match choices.get(self.focus)?.clone() {
                    Choice::Show(tile, _) => Outcome::Show(tile),
                    Choice::New(definition, _) => Outcome::Create(definition),
                    Choice::Dock => Outcome::AskDock,
                    Choice::Theme(card) => Outcome::Theme(card.value),
                    Choice::EditTheme(name) => Outcome::EditTheme(Some(name)),
                    Choice::NewTheme => Outcome::EditTheme(None),
                    Choice::Value(card) => {
                        self.close_gallery(Some(&card.value));
                        return None;
                    }
                })
            }
            Screen::Edit(editor) => editor,
        };
        if editor.is_button(self.focus) {
            return editor.activate(self.focus);
        }
        // as in any form, it goes to the next one
        self.set_focus((self.focus + 1) % self.count());
        None
    }
}

/// The right part of a row.
fn value_rect(row: &Rect) -> Rect {
    let left = row.width * 3 / 10;
    Rect { x: row.x + left, width: row.width - left, ..*row }
}

fn inside_row(i: usize, control: &Control, rect: &Rect) -> Vec<(Target, Rect)> {
    match control {
        Control::Stepper(_) | Control::Tint(_) => {
            let button = |x| Rect { x, width: ROW_HEIGHT.min(rect.width / 3), ..*rect };
            let last = rect.x + rect.width - ROW_HEIGHT.min(rect.width / 3);
            vec![(Target::Step(i, -1), button(rect.x)), (Target::Step(i, 1), button(last))]
        }
        Control::Options(names, _) => split(i, rect, names.len()),
        Control::Colors(_) => split(i, rect, COLOR_NAMES.len()),
        _ => vec![],
    }
}

/// Places of the same width, side by side.
fn split(i: usize, rect: &Rect, count: usize) -> Vec<(Target, Rect)> {
    let width = rect.width / count;
    let place = |value| Rect { x: rect.x + value * width, width, ..*rect };
    (0..count).map(|value| (Target::Value(i, value), place(value))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graphics::WHITE;
    use crate::values::Values;
    use std::path::Path;

    fn grid() -> Grid {
        Grid::new(1280, 800)
    }

    fn kit() -> Rc<Kit> {
        Rc::new(Kit::new(Path::new("/nonexistent")))
    }

    /// source: with its first option after it.
    fn one(source: &str) -> Definition {
        let values = Values::parse(&format!("title = Disk\nsource = {source}"));
        Definition::new("one".into(), values, &kit())
    }

    fn card(value: &str) -> Card {
        Card { value: value.into(), label: value.into(), look: Look::Nothing }
    }

    fn write(menu: &mut Menu, text: &str) {
        for letter in text.chars() {
            assert_eq!(menu.input(Input::Char(letter), &grid()), None);
        }
    }

    fn key(menu: &mut Menu, key: Key) -> Option<Outcome> {
        menu.input(Input::Key(key), &grid())
    }

    fn touch(menu: &mut Menu, target: Target) -> Option<Outcome> {
        let targets = menu.targets(&grid());
        let rect = targets.iter().find(|(other, _)| *other == target).unwrap().1;
        let point = ((rect.x + rect.width / 2) as i32, (rect.y + rect.height / 2) as i32);
        assert_eq!(menu.input(Input::Press(point.0, point.1), &grid()), None);
        menu.input(Input::Release(point.0, point.1), &grid())
    }

    #[test]
    fn choosing() {
        let clock = one("clock");
        let choices = vec![Choice::Show(Tile::Mic, "a".into()), Choice::New(clock.clone(), "b".into())];
        let mut menu = Menu::choose(Cell(0, 0), choices);
        assert_eq!(key(&mut menu, Key::Enter), Some(Outcome::Show(Tile::Mic)));
        assert_eq!(touch(&mut menu, Target::Item(1)), Some(Outcome::Create(clock)));
        // the finger went away before releasing
        menu.input(Input::Press(100, 100), &grid());
        assert_eq!(menu.input(Input::Release(900, 700), &grid()), None);
        assert_eq!(touch(&mut menu, Target::Close), Some(Outcome::Close));
    }

    #[test]
    fn moving_among_the_cards() {
        let choices = (0..10).map(|_| Choice::New(one("clock"), String::new())).collect();
        let mut menu = Menu::choose(Cell(0, 0), choices); // seven and three
        for (pressed, expected) in [
            (Key::Up, 0),
            (Key::More, 1),
            (Key::Down, 8),
            (Key::Down, 8),
            (Key::Up, 1),
            (Key::Less, 0),
            (Key::Less, 9),
        ] {
            key(&mut menu, pressed);
            assert_eq!(menu.focus, expected, "{pressed:?}");
        }
        menu.set_focus(6);
        key(&mut menu, Key::Down); // there is nothing right below
        assert_eq!(menu.focus, 9);
    }

    #[test]
    fn editing_with_the_keyboard() {
        let mut menu = Menu::edit(None, one("disk /"), false, kit());
        key(&mut menu, Key::Erase);
        write(&mut menu, "co q"); // q is a letter here
        key(&mut menu, Key::Enter);
        write(&mut menu, "home");
        key(&mut menu, Key::Down);
        key(&mut menu, Key::More);
        key(&mut menu, Key::Down);
        key(&mut menu, Key::More);
        key(&mut menu, Key::Down);
        let Some(Outcome::Save(saved)) = key(&mut menu, Key::Enter) else { panic!() };
        assert_eq!((saved.title(), saved.args("source").get("folder")), ("Disco q", "/home"));
        assert!(!saved.has_bar() && saved.values.get("color") == Some("accent"));
    }

    #[test]
    fn editing_with_a_finger() {
        let mut menu = Menu::edit(None, one("timer 25"), true, kit());
        for target in [Target::Step(1, 1), Target::Value(2, 1), Target::Value(3, 5), Target::Item(0)] {
            assert_eq!(touch(&mut menu, target), None);
        }
        let edited = menu.edited().unwrap();
        assert_eq!((edited.args("source").get("minutes"), edited.has_bar()), ("30", false));
        assert_eq!(edited.values.get("color"), Some("red"));
        assert!(matches!(touch(&mut menu, Target::Item(4)), Some(Outcome::Save(_))));
    }

    #[test]
    fn choosing_the_size() {
        let mut menu = Menu::dock(SizeForm {
            columns: 7,
            rows: 4,
            has_lyrics: false,
            searches_styles: false,
            saves_power: None,
        });
        for target in [Target::Step(0, -1), Target::Step(1, 1), Target::Step(1, 1)] {
            assert_eq!(touch(&mut menu, target), None);
        }
        assert_eq!(touch(&mut menu, Target::Item(2)), Some(Outcome::Size(Some((6, 6)))));
        assert_eq!(touch(&mut menu, Target::Item(3)), Some(Outcome::Size(None)));
        for _ in 0..20 {
            menu.focus = 0;
            key(&mut menu, Key::Less);
        }
        assert_eq!(touch(&mut menu, Target::Item(2)), Some(Outcome::Size(Some((1, 6)))));
    }

    #[test]
    fn a_command_is_needed() {
        let mut menu = Menu::edit(Some(Cell(0, 0)), one("script"), true, kit());
        let save = menu.count() - 1;
        assert_eq!(touch(&mut menu, Target::Item(save)), None);
        menu.set_focus(1);
        write(&mut menu, "echo 1");
        assert!(matches!(touch(&mut menu, Target::Item(save)), Some(Outcome::Save(_))));
    }

    /// The row of the options that has this name.
    fn row(menu: &Menu, name: &'static str) -> usize {
        let Screen::Edit(form) = &menu.screen else { panic!() };
        (0..form.count()).find(|&i| form.name(i) == crate::lang::tr(name)).unwrap()
    }

    #[test]
    fn a_button() {
        let mut menu = Menu::edit(Some(Cell(0, 0)), one("button"), true, kit());
        let image = Target::Item(row(&menu, "Image"));
        assert!(matches!(touch(&mut menu, image), Some(Outcome::Pick(Gallery::Images, _))));
        let images = || vec![card(""), card("a.png"), card("icon star")];
        menu.open_gallery(images(), String::new());
        assert_eq!(touch(&mut menu, Target::Item(1)), None);
        assert_eq!(menu.edited().unwrap().image(), Some("a.png"));
        row(&menu, "Frames"); // only for files

        // leaving the images leaves the one there was
        touch(&mut menu, image);
        menu.open_gallery(images(), String::new());
        assert_eq!((menu.focus, key(&mut menu, Key::Escape)), (1, None));
        assert_eq!(menu.edited().unwrap().image(), Some("a.png"));

        let tap = row(&menu, "When touched");
        assert!(matches!(touch(&mut menu, Target::Item(tap)), Some(Outcome::Pick(Gallery::Actions, _))));
        menu.open_gallery(vec![card(""), card("open")], String::new());
        assert_eq!(touch(&mut menu, Target::Item(1)), None);
        let save = menu.count() - 1;
        assert_eq!(touch(&mut menu, Target::Item(save)), None); // it does not say what to open
        menu.set_focus(tap + 1);
        write(&mut menu, "a.com");
        let Some(Outcome::Save(saved)) = touch(&mut menu, Target::Item(save)) else { panic!() };
        assert_eq!((saved.action("tap"), saved.args("tap").get("what")), (Some("open"), "a.com"));
    }

    #[test]
    fn dropping_an_image() {
        let path = std::env::temp_dir().join(format!("jogakbo dropped {}.png", std::process::id()));
        std::fs::write(&path, "").unwrap();
        let mut menu = Menu::edit(None, one("button"), true, kit());
        menu.set_focus(row(&menu, "Image"));
        menu.open_gallery(vec![card("")], String::new());
        let text = format!("'{}", path.display());
        let (last, start) = text.split_at(text.len() - 1);
        write(&mut menu, last);
        let dropped = menu.input(Input::Char(start.chars().next().unwrap()), &grid());
        assert_eq!(dropped, Some(Outcome::Import(path.clone())));
        write(&mut menu, "' "); // the rest of what the terminal writes
        menu.add_card(card("new.png"));
        assert_eq!(key(&mut menu, Key::Enter), None);
        assert_eq!(menu.edited().unwrap().image(), Some("new.png"));
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn deleting_asks_twice() {
        let mut menu = Menu::edit(None, one("clock"), true, kit());
        key(&mut menu, Key::Up); // the last one
        assert_eq!(key(&mut menu, Key::Enter), None);
        key(&mut menu, Key::Up);
        key(&mut menu, Key::Down);
        assert_eq!(key(&mut menu, Key::Enter), None);
        assert_eq!(key(&mut menu, Key::Enter), Some(Outcome::Delete("one".into())));
    }

    /// In any screen, everything can be reached with a finger and nothing is outside.
    #[test]
    fn small_screens() {
        for (width, height) in [(1280, 800), (540, 1170), (480, 320), (200, 215)] {
            let grid = Grid::new(width, height);
            let tile = || Image::new(TILE_WIDTH, TILE_HEIGHT, WHITE);
            let choices = (0..12).map(|_| Choice::New(one("clock"), String::new())).collect();
            let script = one(&format!("script {}", "x".repeat(200)));
            for mut menu in [
                Menu::choose(Cell(0, 0), choices),
                Menu::edit(None, script, true, kit()),
                Menu::dock(SizeForm {
                    columns: 14,
                    rows: 10,
                    has_lyrics: true,
                    searches_styles: true,
                    saves_power: Some(true),
                }),
            ] {
                let mut seen = vec![];
                for _ in 0..menu.count() {
                    let previews = menu.visible_choices(&grid).iter().map(|_| tile()).collect();
                    menu.draw(&grid, previews, Some(tile()), true);
                    for (target, rect) in menu.targets(&grid) {
                        assert!(rect.x + rect.width <= width && rect.y + rect.height <= height, "{rect:?}");
                        seen.push(target);
                    }
                    menu.touch(Target::NextPage, &grid);
                }
                let is_seen = |i| seen.contains(&Target::Item(i));
                assert!((0..menu.count()).all(is_seen), "{width}x{height}");
            }
        }
    }
}
