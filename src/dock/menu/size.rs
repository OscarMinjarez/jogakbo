//! How many tiles the dock has. If they are chosen, it is always the same dock, larger or smaller;
//! otherwise, as many as fit.
use super::editor::{Control, Form};
use super::Outcome;
use crate::graphics::{Image, BACKGROUND, BLACK, TEXT, TILE_HEIGHT, TILE_WIDTH};
use crate::graphics::{MAX_COLUMNS, MAX_ROWS};
use crate::lang::{fill, tr};

const COLUMNS: usize = 0;
const ROWS: usize = 1;
const SAVE: usize = 2;
const AUTOMATIC: usize = 3;

pub struct SizeForm {
    pub columns: usize,
    pub rows: usize,
}

impl Form for SizeForm {
    fn title(&self) -> &'static str {
        tr("How many tiles?")
    }

    fn count(&self) -> usize {
        AUTOMATIC + 1
    }

    fn name(&self, i: usize) -> String {
        match i {
            COLUMNS => tr("Columns").into(),
            ROWS => tr("Rows").into(),
            SAVE => fill("Always {} x {}", &[&self.columns, &self.rows]),
            _ => tr("As many as fit").into(),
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
            _ => Some(Outcome::Size(None)),
        }
    }

    /// The dock in small.
    fn picture(&self) -> Option<Image> {
        const GAP: usize = 3;
        let mut image = Image::new(TILE_WIDTH, TILE_HEIGHT, BLACK);
        const MARGIN: usize = 10;
        let side = |length: usize, count: usize| (length - 2 * MARGIN - (count - 1) * GAP) / count;
        let side = side(TILE_WIDTH, self.columns).min(side(TILE_HEIGHT, self.rows));
        let start = |length: usize, count: usize| (length + GAP - count * (side + GAP)) / 2;
        let (left, top) = (start(TILE_WIDTH, self.columns), start(TILE_HEIGHT, self.rows));
        for (column, row) in (0..self.columns).flat_map(|x| (0..self.rows).map(move |y| (x, y))) {
            let (x, y) = ((left + column * (side + GAP)) as i32, (top + row * (side + GAP)) as i32);
            image.rect(x, y, side as i32, side as i32, BACKGROUND);
            image.frame(x, y, side as i32, side as i32, 1, TEXT);
        }
        Some(image)
    }

    fn caption(&self) -> &'static str {
        ""
    }
}
