//! The full screen that opens when an empty place is touched: a gallery with what can go there, or
//! the options of a tile. It is used with a finger, the mouse or the keyboard.
mod draw;
mod editor;
mod size;

pub use draw::{draw_cross, draw_grid, draw_pencil, draw_plus};

use super::canvas::Rect;
use super::layout::{Cell, Tile};
use crate::graphics::{Grid, Image, GAP, TILE_HEIGHT, TILE_WIDTH};
use crate::input::{Input, Key};
use crate::tiles::custom::Definition;
use editor::{Control, Editor, Form};
use size::SizeForm;
use std::path::PathBuf;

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

/// Something that can fill a place.
#[derive(Clone, PartialEq, Debug)]
pub enum Choice {
    /// A tile that exists but is not shown.
    Show(Tile, String),
    /// One that does not exist yet.
    New(Definition),
    /// To have more places, or fewer.
    Size,
    /// For a tile; None is without an image.
    Image(Option<String>),
}

/// What the dock has to do.
#[derive(PartialEq, Debug)]
pub enum Outcome {
    Close,
    Show(Tile),
    Create(Definition),
    Save(Definition),
    Delete(String),
    /// To choose the image of the tile that is being changed.
    AskImage,
    /// To copy an image that was dropped on the terminal.
    Import(PathBuf),
    /// To choose how many tiles there are.
    AskSize,
    /// Columns and rows, or as many as fit.
    Size(Option<(usize, usize)>),
}

pub struct Menu {
    /// The place that was touched. None if it is to change a tile that already has one.
    pub cell: Option<Cell>,
    screen: Screen,
    focus: usize,
    pressed: Option<Target>,
    pub error: Option<String>,
    /// While an image is being chosen, the options where it goes.
    back: Option<Back>,
}

struct Back {
    form: Box<dyn Form>,
    focus: usize,
    /// Where the images are.
    hint: String,
    /// A path that is being dropped: the terminal writes it.
    dropped: String,
}

enum Screen {
    Choose(Vec<Choice>),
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
    pub fn choose(cell: Cell, choices: Vec<Choice>) -> Menu {
        Menu {
            cell: Some(cell),
            screen: Screen::Choose(choices),
            focus: 0,
            pressed: None,
            error: None,
            back: None,
        }
    }

    /// can_run: whether there is somebody to do what it asks for when it is touched.
    pub fn edit(cell: Option<Cell>, definition: Definition, can_run: bool) -> Menu {
        let editor = Editor::new(definition, cell.is_some(), can_run);
        let focus = editor.first_focus();
        Menu { cell, screen: Screen::Edit(Box::new(editor)), focus, pressed: None, error: None, back: None }
    }

    pub fn size(columns: usize, rows: usize) -> Menu {
        let form = Box::new(SizeForm { columns, rows });
        Menu { cell: None, screen: Screen::Edit(form), focus: 0, pressed: None, error: None, back: None }
    }

    /// Shows the images there are, over the options of the tile.
    pub fn choose_image(&mut self, names: Vec<String>, hint: String) {
        let choices: Vec<Choice> =
            std::iter::once(None).chain(names.into_iter().map(Some)).map(Choice::Image).collect();
        let current = match &self.screen {
            Screen::Edit(form) => Choice::Image(form.image(self.focus)),
            Screen::Choose(_) => return,
        };
        let focus = choices.iter().position(|choice| *choice == current).unwrap_or(0);
        if let Screen::Edit(form) = std::mem::replace(&mut self.screen, Screen::Choose(choices)) {
            self.back = Some(Back { form, focus: self.focus, hint, dropped: String::new() });
        }
        self.focus = focus;
        self.error = None;
    }

    /// One that was just copied, ready to be chosen.
    pub fn add_image(&mut self, name: String) {
        let Screen::Choose(choices) = &mut self.screen else { return };
        let choice = Choice::Image(Some(name));
        self.focus = choices.iter().position(|other| *other == choice).unwrap_or_else(|| {
            choices.insert(1, choice);
            1
        });
        self.error = None;
    }

    /// Back to the options, with another image or with the same one.
    fn end_image(&mut self, chosen: Option<Choice>) {
        let Some(mut back) = self.back.take() else { return };
        self.error = None;
        if let Some(Choice::Image(name)) = chosen {
            back.form.set_image(back.focus, name);
        }
        self.focus = back.focus;
        self.screen = Screen::Edit(back.form);
    }

    /// Letter by letter, a path that is dropped on the terminal. Some once there is such an image.
    fn drop_letter(&mut self, letter: char) -> Option<Outcome> {
        const LONGEST: usize = 1000;
        let dropped = &mut self.back.as_mut()?.dropped;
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
            Screen::Choose(_) => None,
        };
        picture.unwrap_or_else(|| Image::new(TILE_WIDTH, TILE_HEIGHT, crate::graphics::BLACK))
    }

    /// The tile as it is now, to draw it beside its options.
    pub fn edited(&self) -> Option<&Definition> {
        match &self.screen {
            Screen::Choose(_) => None,
            Screen::Edit(form) => form.definition(),
        }
    }

    /// Those of the page that is seen, to draw them.
    pub fn visible_choices(&self, grid: &Grid) -> Vec<Choice> {
        match &self.screen {
            Screen::Choose(choices) => choices[self.page(grid)].to_vec(),
            Screen::Edit(_) => vec![],
        }
    }

    fn count(&self) -> usize {
        match &self.screen {
            Screen::Choose(choices) => choices.len(),
            Screen::Edit(form) => form.count(),
        }
    }

    /// Columns and rows of cards. None if they do not fit, or if there are none.
    fn cards(&self, grid: &Grid) -> Option<(usize, usize)> {
        let rows = (grid.height + GAP).saturating_sub(TOP) / CARD_STEP;
        (matches!(self.screen, Screen::Choose(_)) && rows > 0).then_some((grid.columns, rows))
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
            self.end_image(None);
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
                    Screen::Choose(_) => true,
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
            (Key::Up, Screen::Choose(_)) => {
                self.set_focus(self.focus.checked_sub(columns).unwrap_or(self.focus))
            }
            (Key::Down, Screen::Choose(_)) if self.focus / columns < (count - 1) / columns => {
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
            Screen::Choose(choices) => {
                return Some(match choices.get(self.focus)?.clone() {
                    Choice::Show(tile, _) => Outcome::Show(tile),
                    Choice::Size => Outcome::AskSize,
                    Choice::New(definition) => Outcome::Create(definition),
                    image => {
                        self.end_image(Some(image));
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
        Control::Stepper(_) => {
            let button = |x| Rect { x, width: ROW_HEIGHT.min(rect.width / 3), ..*rect };
            let last = rect.x + rect.width - ROW_HEIGHT.min(rect.width / 3);
            vec![(Target::Step(i, -1), button(rect.x)), (Target::Step(i, 1), button(last))]
        }
        Control::Options(names, _) => split(i, rect, names.len()),
        Control::Colors(_) => split(i, rect, crate::tiles::custom::COLORS.len()),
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
    use crate::tiles::custom::{Action, Source};

    fn grid() -> Grid {
        Grid::new(1280, 800)
    }

    fn one(source: Source) -> Definition {
        Definition::new("one".into(), "Disk".into(), source)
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
        let clock = one(Source::Clock);
        let choices = vec![Choice::Show(Tile::Mic, "a".into()), Choice::New(clock.clone())];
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
        let choices = (0..10).map(|_| Choice::New(one(Source::Clock))).collect();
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
        let mut menu = Menu::edit(None, one(Source::Disk("/".into())), false);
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
        assert_eq!((saved.title.as_str(), &saved.source), ("Disco q", &Source::Disk("/home".into())));
        assert!(!saved.has_bar && saved.color == 1);
    }

    #[test]
    fn editing_with_a_finger() {
        let mut menu = Menu::edit(None, one(Source::Timer(25)), true);
        for target in [Target::Step(1, 1), Target::Value(2, 0), Target::Value(3, 4), Target::Item(2)] {
            assert_eq!(touch(&mut menu, target), None);
        }
        let edited = menu.edited().unwrap();
        assert_eq!((&edited.source, edited.has_bar, edited.color), (&Source::Timer(30), false, 4));
        assert!(matches!(touch(&mut menu, Target::Item(4)), Some(Outcome::Save(_))));
    }

    #[test]
    fn choosing_the_size() {
        let mut menu = Menu::size(7, 4);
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
        let mut menu = Menu::edit(Some(Cell(0, 0)), one(Source::Script(String::new())), true);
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
        let mut menu = Menu::edit(Some(Cell(0, 0)), one(Source::Button), true);
        let image = Target::Item(row(&menu, "Image"));
        assert_eq!(touch(&mut menu, image), Some(Outcome::AskImage));
        menu.choose_image(vec!["a.png".into(), "icon star".into()], String::new());
        assert_eq!(touch(&mut menu, Target::Item(1)), None);
        assert_eq!(menu.edited().unwrap().image.as_deref(), Some("a.png"));
        row(&menu, "Frames"); // only for files

        // leaving the images leaves the one there was
        assert_eq!(touch(&mut menu, image), Some(Outcome::AskImage));
        menu.choose_image(vec!["a.png".into(), "icon star".into()], String::new());
        assert_eq!((menu.focus, key(&mut menu, Key::Escape)), (1, None));
        assert_eq!(menu.edited().unwrap().image.as_deref(), Some("a.png"));

        let tap = row(&menu, "When touched");
        assert_eq!(touch(&mut menu, Target::Value(tap, 1)), None);
        let save = menu.count() - 1;
        assert_eq!(touch(&mut menu, Target::Item(save)), None); // it does not say what to open
        menu.set_focus(tap + 1);
        write(&mut menu, "a.com");
        assert_eq!(touch(&mut menu, Target::Value(tap, 2)), None); // a command: the text stays
        let Some(Outcome::Save(saved)) = touch(&mut menu, Target::Item(save)) else { panic!() };
        assert_eq!(saved.tap, Action::Run("a.com".into()));
    }

    #[test]
    fn dropping_an_image() {
        let path = std::env::temp_dir().join(format!("jogakbo dropped {}.png", std::process::id()));
        std::fs::write(&path, "").unwrap();
        let mut menu = Menu::edit(None, one(Source::Button), true);
        menu.set_focus(row(&menu, "Image"));
        menu.choose_image(vec![], String::new());
        let text = format!("'{}", path.display());
        let (last, start) = text.split_at(text.len() - 1);
        write(&mut menu, last);
        let dropped = menu.input(Input::Char(start.chars().next().unwrap()), &grid());
        assert_eq!(dropped, Some(Outcome::Import(path.clone())));
        write(&mut menu, "' "); // the rest of what the terminal writes
        menu.add_image("new.png".into());
        assert_eq!(key(&mut menu, Key::Enter), None);
        assert_eq!(menu.edited().unwrap().image.as_deref(), Some("new.png"));
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn deleting_asks_twice() {
        let mut menu = Menu::edit(None, one(Source::Clock), true);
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
            let choices = (0..12).map(|_| Choice::New(one(Source::Clock))).collect();
            let script = one(Source::Script("x".repeat(200)));
            for mut menu in
                [Menu::choose(Cell(0, 0), choices), Menu::edit(None, script, true), Menu::size(14, 10)]
            {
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
