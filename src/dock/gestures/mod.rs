//! What the fingers, or the mouse, do on the dock:
//! - a tap makes the tile react, controls the music and the volume, or opens the programs of the PC;
//! - sliding on a bar changes the volume;
//! - dragging a tile carries it to another place;
//! - after a long press without moving, a border with handles stays around the tile, to stretch
//!   it, and with buttons to remove it or to change its options. A touch outside ends that;
//! - a tap in an empty place opens the menu to put something there.
mod geometry;
#[cfg(test)]
mod tests;

use super::canvas::{Overlay, Rect, BADGE};
use super::layout::{Cell, Layout, Place, Tile};
use super::{place_rect, Dock};
use crate::graphics::{Grid, Image, Span, TILE_HEIGHT, TILE_WIDTH};
use crate::input::{Command, Input, Key};
use geometry::{contains, nearest_line, nearest_place, sides_at, stretched, Point, Sides};

const LONG_PRESS_SECONDS: f64 = 0.5;
/// The border goes away if nobody touches it for this long.
const SELECTION_SECONDS: f64 = 10.0;
/// A finger always moves a bit: less than this is still.
const STILL_DISTANCE: i32 = 24;
const SLIDE_DISTANCE: i32 = 10;

#[derive(Default)]
pub struct Gestures {
    held: Option<Held>,
    selected: Option<Selection>,
    /// The empty cell under the finger, and where it was touched.
    empty: Option<(Cell, Point)>,
}

/// The tile under the finger.
struct Held {
    tile: Tile,
    /// Where and when it was touched.
    start: Point,
    since: f64,
    /// The place of the tile at that moment, in pixels.
    origin: Rect,
    action: Action,
}

enum Action {
    /// It has not moved yet.
    Wait,
    /// On a button of a corner, that does it when it is released.
    Remove,
    Edit,
    AskDock,
    /// Nothing else to do until it is released.
    Done,
    /// A bar of the volume follows the finger.
    Slide,
    /// The tile follows the finger.
    Carry {
        image: Image,
        border: Rect,
        target: Cell,
    },
    /// Some sides of the tile follow the finger. The rest of the tiles start from this layout.
    Stretch {
        sides: Sides,
        border: Rect,
        layout: Box<Layout>,
    },
}

/// The tile with a border and handles.
struct Selection {
    tile: Tile,
    until: f64,
}

impl Held {
    /// The point where it was touched, from the corner of the tile.
    fn grip(&self) -> Point {
        (self.start.0 - self.origin.x as i32, self.start.1 - self.origin.y as i32)
    }
}

impl Gestures {
    /// The tile under a finger that has not moved.
    pub fn waiting(&self) -> Option<Tile> {
        self.held.as_ref().filter(|held| matches!(held.action, Action::Wait)).map(|held| held.tile)
    }

    pub fn is_idle(&self) -> bool {
        self.held.is_none()
    }

    /// If this tile is in the air, its new image goes there. Returns the image if it is not.
    pub fn draw_carried(&mut self, tile: Tile, image: Image) -> Option<Image> {
        match &mut self.held {
            Some(Held { tile: held, action: Action::Carry { image: carried, .. }, .. }) if *held == tile => {
                *carried = image;
                None
            }
            _ => Some(image),
        }
    }

    pub fn overlay(&self, grid: &Grid, layout: &Layout) -> Option<Overlay<'_>> {
        if let Some(held) = &self.held {
            let span = layout.place(held.tile)?.span;
            match &held.action {
                Action::Carry { image, border, target } => {
                    let target = place_rect(grid, Place { cell: *target, span });
                    return Some(Overlay {
                        image: Some(image),
                        border: *border,
                        target: Some(target),
                        handles: true,
                        badges: if *border == held.origin { badges(held.tile) } else { (false, false) },
                    });
                }
                Action::Stretch { border, .. } => {
                    let target = place_rect(grid, layout.place(held.tile)?);
                    return Some(Overlay {
                        image: None,
                        border: *border,
                        target: Some(target),
                        handles: true,
                        badges: (false, false),
                    });
                }
                _ => {}
            }
        }
        let tile = self.selected.as_ref()?.tile;
        let border = place_rect(grid, layout.place(tile)?);
        Some(Overlay { image: None, border, target: None, handles: true, badges: badges(tile) })
    }
}

/// Everything can be removed, but only what the person made has options.
fn badges(tile: Tile) -> (bool, bool) {
    (true, tile.custom_name().is_some())
}

impl Dock {
    pub fn input(&mut self, input: Input, now: f64) {
        if self.menu.is_some() {
            return self.input_menu(input, now);
        }
        if self.apps.is_some() {
            return self.input_apps(input);
        }
        match input {
            Input::Key(key) => self.press_key(key, now),
            Input::Press(x, y) => self.press((x, y), now),
            Input::Drag(x, y) => self.drag((x, y), now),
            Input::Release(..) => self.release(now),
            Input::Char(_) | Input::Quit => {}
        }
    }

    /// Leaves the border around a tile.
    pub(super) fn select(&mut self, tile: Tile, now: f64) {
        self.gestures.selected = Some(Selection { tile, until: now + SELECTION_SECONDS });
    }

    /// What happens just because time goes by.
    pub(super) fn update_gestures(&mut self, now: f64) {
        let is_long_press = self.gestures.held.as_ref().is_some_and(|held| {
            matches!(held.action, Action::Wait) && now - held.since >= LONG_PRESS_SECONDS
        });
        if is_long_press {
            self.lift();
        }
        let is_over = self.gestures.selected.as_ref().is_some_and(|selection| now >= selection.until);
        if is_over && self.gestures.held.is_none() {
            self.gestures.selected = None;
        }
    }

    fn press_key(&mut self, key: Key, now: f64) {
        let command = match key {
            Key::Play => Some(Command::Media("play")),
            Key::Next => Some(Command::Media("next")),
            Key::Previous => Some(Command::Media("previous")),
            Key::Add => {
                if self.gestures.is_idle() {
                    self.gestures.selected = None;
                    match self.layout.first_free(&self.grid) {
                        Some(cell) => self.open_menu(cell),
                        None => self.ask_dock(), // it is full
                    }
                }
                None
            }
            Key::Size => {
                if self.gestures.is_idle() {
                    self.gestures.selected = None;
                    self.ask_dock();
                }
                None
            }
            Key::Theme => {
                if self.gestures.is_idle() {
                    self.gestures.selected = None;
                    self.ask_theme();
                }
                None
            }
            Key::Lyrics => {
                if self.gestures.is_idle() {
                    self.change_lyrics();
                }
                None
            }
            Key::Escape => {
                self.gestures.selected = None;
                None
            }
            _ => self.volume.press_key(key, now),
        };
        self.commands.extend(command);
    }

    fn press(&mut self, point: Point, now: f64) {
        self.finish_change(now); // in case the end of the previous touch got lost
        self.gestures.held = None;
        self.gestures.empty = None;
        if let Some(Selection { tile, .. }) = self.gestures.selected {
            self.press_selected(tile, point, now);
            return;
        }
        self.gestures.held = self.tile_at(point, now);
        // the ones of the person are seen pressed
        self.is_stale |= self.gestures.waiting().is_some_and(|tile| tile.custom_name().is_some());
        if self.gestures.held.is_none() {
            self.gestures.empty = self.empty_cell_at(point).map(|cell| (cell, point));
        }
    }

    /// The selected tile can be stretched from its sides and carried from the middle.
    fn press_selected(&mut self, tile: Tile, point: Point, now: f64) {
        let Some(place) = self.layout.place(tile) else { return };
        let origin = place_rect(&self.grid, place);
        let held = |action| Held { tile, start: point, since: now, origin, action };
        let (x, y) = (point.0 - origin.x as i32, point.1 - origin.y as i32);
        let badge = BADGE as i32;
        let is_right = (origin.width as i32 - badge..origin.width as i32).contains(&x);
        if (0..badge).contains(&y) && is_right {
            self.gestures.held = Some(held(Action::Remove));
        } else if (0..badge).contains(&y) && (0..badge).contains(&x) && badges(tile).1 {
            self.gestures.held = Some(held(Action::Edit));
        } else if (origin.height as i32 - badge..origin.height as i32).contains(&y) && (0..badge).contains(&x)
        {
            self.gestures.held = Some(held(Action::AskDock));
        } else if let Some(sides) = sides_at(&origin, point) {
            let action = Action::Stretch { sides, border: origin, layout: Box::new(self.layout.clone()) };
            self.gestures.held = Some(held(action));
        } else if contains(&origin, point) {
            self.gestures.held = Some(held(Action::Wait));
            self.lift();
        } else {
            self.gestures.selected = None;
        }
    }

    fn drag(&mut self, point: Point, now: f64) {
        let is_far =
            |start: Point| (point.0 - start.0).abs().max((point.1 - start.1).abs()) >= STILL_DISTANCE;
        self.gestures.empty = self.gestures.empty.filter(|(_, start)| !is_far(*start));
        let Some(held) = &mut self.gestures.held else { return };
        let (moved_x, moved_y) = (point.0 - held.start.0, point.1 - held.start.1);
        let grip = held.grip();
        match &held.action {
            Action::Wait => {
                let is_sideways = moved_x.abs() >= SLIDE_DISTANCE && moved_x.abs() > moved_y.abs();
                if held.tile == Tile::Volume && is_sideways && self.volume.grab(grip.1) {
                    held.action = Action::Slide;
                    self.commands.extend(self.volume.slide(grip.0 + moved_x, now));
                } else if moved_x.abs().max(moved_y.abs()) >= STILL_DISTANCE {
                    self.lift();
                    self.carry(moved_x, moved_y);
                }
            }
            Action::Slide => self.commands.extend(self.volume.slide(grip.0 + moved_x, now)),
            Action::Carry { .. } => self.carry(moved_x, moved_y),
            Action::Stretch { .. } => self.stretch(moved_x, moved_y),
            Action::Remove | Action::Edit | Action::AskDock if is_far(held.start) => {
                held.action = Action::Done
            }
            Action::Remove | Action::Edit | Action::AskDock | Action::Done => {}
        }
    }

    fn release(&mut self, now: f64) {
        self.finish_change(now);
        if let Some((cell, _)) = self.gestures.empty.take() {
            return self.open_menu(cell);
        }
        let Some(held) = self.gestures.held.take() else { return };
        self.is_stale |= held.tile.custom_name().is_some();
        match held.action {
            Action::Wait if held.tile == Tile::Pet => self.touch_pet(held.since, now),
            Action::Wait => self.tap(held.tile, held.grip(), now),
            Action::Remove => {
                self.gestures.selected = None;
                self.remove(held.tile);
            }
            Action::Edit => {
                self.gestures.selected = None;
                self.edit(held.tile);
            }
            Action::AskDock => {
                self.gestures.selected = None;
                self.ask_dock();
            }
            _ => {}
        }
    }

    fn tap(&mut self, tile: Tile, (x, y): Point, now: f64) {
        match tile {
            Tile::Music => {
                let Some(place) = self.layout.place(tile) else { return };
                let command = self.music.tap(place.span, x, y, now);
                self.commands.push(command);
                self.is_stale = true;
            }
            Tile::Messages => {
                if let Some(app) = self.messages.app() {
                    self.commands.push(Command::Open(app.key));
                    self.poke(tile);
                }
            }
            Tile::Pc => self.open_apps(now),
            Tile::Mic => {
                self.commands.extend(self.mic.tap());
                self.poke(tile);
            }
            Tile::Lyrics => {
                let Some(place) = self.layout.place(tile) else { return };
                let offset = self.music.tap_lyrics(place.span, x, y, now);
                self.changes.extend(offset.map(|offset| ("lyrics_offset".into(), offset)));
                self.is_stale = true;
            }
            Tile::Volume if self.volume.grab(y) => self.commands.extend(self.volume.slide(x, now)),
            Tile::Volume => self.commands.extend(self.volume.tap(x, y, now)),
            Tile::Claude | Tile::Weather | Tile::Pet => self.poke(tile),
            Tile::Custom(_) => {
                self.tap_custom(tile, now);
            }
        }
    }

    fn tile_at(&self, point: Point, now: f64) -> Option<Held> {
        self.layout.tiles().find_map(|(tile, place)| {
            let origin = place_rect(&self.grid, place);
            let is_visible = match tile {
                Tile::Volume => self.volume.is_visible(),
                Tile::Mic => self.mic.is_visible(),
                _ => true,
            };
            let held = Held { tile, start: point, since: now, origin, action: Action::Wait };
            (is_visible && contains(&origin, point)).then_some(held)
        })
    }

    fn empty_cell_at(&self, point: Point) -> Option<Cell> {
        let cells = (0..self.grid.columns).flat_map(|x| (0..self.grid.rows).map(move |y| Cell(x, y)));
        cells.into_iter().find(|&cell| {
            let place = Place { cell, span: Span::new(1, 1) };
            self.layout.is_free(cell) && contains(&place_rect(&self.grid, place), point)
        })
    }

    /// Takes the held tile off the grid, leaving its place empty.
    fn lift(&mut self) {
        let Some(held) = &mut self.gestures.held else { return };
        let Some(place) = self.layout.place(held.tile) else { return };
        let image = self.canvas.copy(held.origin);
        held.action = Action::Carry { image, border: held.origin, target: place.cell };
        self.canvas.clear_place(&self.grid, place);
    }

    fn carry(&mut self, moved_x: i32, moved_y: i32) {
        let Some(held) = &mut self.gestures.held else { return };
        let Some(Place { span, .. }) = self.layout.place(held.tile) else { return };
        let Action::Carry { border, target, .. } = &mut held.action else { return };
        let max_x = self.grid.width - border.width;
        let max_y = self.grid.height - border.height;
        border.x = (held.origin.x as i32 + moved_x).clamp(0, max_x as i32) as usize;
        border.y = (held.origin.y as i32 + moved_y).clamp(0, max_y as i32) as usize;
        let column = nearest_line(border.x, self.grid.margin_x, TILE_WIDTH);
        let row = nearest_line(border.y, self.grid.margin_y, TILE_HEIGHT);
        *target = Cell(column.min(self.grid.columns - span.columns), row.min(self.grid.rows - span.rows));
    }

    /// The border follows the finger, and the tile takes the cells that are closest to it.
    fn stretch(&mut self, moved_x: i32, moved_y: i32) {
        let Some(held) = &mut self.gestures.held else { return };
        let tile = held.tile;
        let Action::Stretch { sides, border, layout } = &mut held.action else { return };
        *border = stretched(&held.origin, *sides, (moved_x, moved_y), &self.grid);
        let new = layout.with(&self.grid, tile, nearest_place(border, &self.grid));
        if let Some(new) = new.filter(|new| *new != self.layout) {
            self.set_layout(new);
        }
    }

    /// The tile stays where it is now.
    fn finish_change(&mut self, now: f64) {
        let Some(held) = &mut self.gestures.held else { return };
        let tile = held.tile;
        let selection = Selection { tile, until: now + SELECTION_SECONDS };
        let old = match std::mem::replace(&mut held.action, Action::Done) {
            Action::Carry { target, border, .. } => {
                let is_still = border == held.origin;
                self.gestures.selected = is_still.then_some(selection);
                self.drop_at(tile, target)
            }
            Action::Stretch { layout, .. } => {
                self.gestures.selected = Some(selection);
                *layout
            }
            other => {
                held.action = other;
                return;
            }
        };
        if self.layout != old {
            self.save_places();
        }
    }

    /// Puts the tile that was in the air in a cell, or back if there is no room. Returns the
    /// layout from before.
    fn drop_at(&mut self, tile: Tile, cell: Cell) -> Layout {
        let old = self.layout.clone();
        let place = old.place(tile).map(|place| Place { cell, ..place });
        let new = place.and_then(|place| old.with(&self.grid, tile, place));
        self.set_layout(new.unwrap_or_else(|| old.clone()));
        old
    }
}
