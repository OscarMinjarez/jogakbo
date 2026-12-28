//! What is of the whole dock: its theme, the lyrics, the battery and how many tiles it has. If they are chosen, it is always the same dock, larger or smaller;
//! otherwise, as many as fit.
use super::form::{Control, Form};
use super::Outcome;
use crate::graphics::{theme, Image, TILE_HEIGHT, TILE_WIDTH};
use crate::graphics::{MAX_COLUMNS, MAX_ROWS};
use crate::lang::{fill, tr};

const COLUMNS: usize = 0;
const ROWS: usize = 1;
const SAVE: usize = 2;
const AUTOMATIC: usize = 3;
const THEME: usize = 4;
const STYLES: usize = 5;
const LYRICS: usize = 6;
/// Only where the dock controls the light of the screen.
const POWER: usize = 7;

pub struct SizeForm {
    pub columns: usize,
    pub rows: usize,
    pub has_lyrics: bool,
    pub searches_styles: bool,
    pub saves_power: Option<bool>,
}

impl Form for SizeForm {
    fn title(&self) -> String {
        tr("The dock").into()
    }

    fn count(&self) -> usize {
        if self.saves_power.is_some() {
            POWER + 1
        } else {
            POWER
        }
    }

    fn name(&self, i: usize) -> String {
        match i {
            COLUMNS => tr("Columns").into(),
            ROWS => tr("Rows").into(),
            SAVE => fill("Always {} x {}", &[&self.columns, &self.rows]),
            AUTOMATIC => tr("As many as fit").into(),
            THEME => tr("Change the theme").into(),
            STYLES if self.searches_styles => tr("Do not ask for the style of the songs").into(),
            STYLES => tr("Dance each style, asking Apple Music").into(),
            POWER if self.saves_power == Some(true) => tr("Do not save battery").into(),
            POWER => tr("Save battery").into(),
            _ if self.has_lyrics => tr("Hide the lyrics").into(),
            // whoever turns them on has to know where the names of the songs go
            _ => tr("Show lyrics, from lrclib.net").into(),
        }
    }

    fn control(&self, i: usize) -> Control {
        match i {
            COLUMNS => Control::Stepper(self.columns.to_string()),
            ROWS => Control::Stepper(self.rows.to_string()),
            SAVE => Control::Save(true),
            _ => Control::Button,
        }
    }

    fn adjust(&mut self, i: usize, step: isize) {
        let (value, max) = match i {
            COLUMNS => (&mut self.columns, MAX_COLUMNS),
            ROWS => (&mut self.rows, MAX_ROWS),
            _ => return,
        };
        *value = value.saturating_add_signed(step).clamp(1, max);
    }

    fn activate(&mut self, i: usize) -> Option<Outcome> {
        match i {
            SAVE => Some(Outcome::Size(Some((self.columns, self.rows)))),
            AUTOMATIC => Some(Outcome::Size(None)),
            THEME => Some(Outcome::AskTheme),
            STYLES => Some(Outcome::StyleSearch),
            LYRICS => Some(Outcome::Lyrics),
            _ => Some(Outcome::PowerSaving),
        }
    }

    /// The dock in small.
    fn picture(&self) -> Option<Image> {
        const GAP: usize = 3;
        let mut image = Image::new(TILE_WIDTH, TILE_HEIGHT, theme().background);
        const MARGIN: usize = 10;
        let side = |length: usize, count: usize| (length - 2 * MARGIN - (count - 1) * GAP) / count;
        let side = side(TILE_WIDTH, self.columns).min(side(TILE_HEIGHT, self.rows));
        let start = |length: usize, count: usize| (length + GAP - count * (side + GAP)) / 2;
        let (left, top) = (start(TILE_WIDTH, self.columns), start(TILE_HEIGHT, self.rows));
        for (column, row) in (0..self.columns).flat_map(|x| (0..self.rows).map(move |y| (x, y))) {
            let (x, y) = ((left + column * (side + GAP)) as i32, (top + row * (side + GAP)) as i32);
            image.rect(x, y, side as i32, side as i32, theme().ground);
            image.frame(x, y, side as i32, side as i32, 1, theme().text);
        }
        Some(image)
    }
}
