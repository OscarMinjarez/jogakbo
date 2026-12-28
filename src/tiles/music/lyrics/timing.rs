//! Moves the lyrics a bit sooner or later. The buttons are seen for some seconds after touching
//! their tile.
use crate::graphics::{font, mix, Image, Pixel, Span, CLEAR};
use crate::lang::{fill, tr};

/// What each touch of a button moves them, in seconds, and how far they can go.
const STEP: f64 = 0.25;
const MAX_OFFSET: f64 = 10.0;
const SHOWN_SECONDS: f64 = 5.0;
/// Height of the line that says how much, and of the buttons below.
const TEXT_HEIGHT: usize = 30;
const BUTTON_HEIGHT: usize = 44;
const SPACE: usize = 6;
/// Height of all of it, at the bottom of the tile.
pub const HEIGHT: usize = TEXT_HEIGHT + BUTTON_HEIGHT + SPACE;

#[derive(Default)]
pub struct Timing {
    /// Seconds that they are ahead of the song; behind it if it is negative.
    pub offset: f64,
    shown_until: f64,
}

impl Timing {
    /// The value of jogakbo.conf.
    pub fn parse(text: Option<&str>) -> Timing {
        let offset = text.and_then(|text| text.parse().ok()).filter(|offset: &f64| offset.is_finite());
        Timing { offset: offset.unwrap_or(0.0).clamp(-MAX_OFFSET, MAX_OFFSET), shown_until: 0.0 }
    }

    pub fn is_shown(&self, now: f64) -> bool {
        now < self.shown_until
    }

    /// The first touch shows the buttons. Whether the offset has changed.
    pub fn tap(&mut self, span: Span, x: i32, y: i32, now: f64) -> bool {
        let was_shown = self.is_shown(now);
        let y = y - (span.height() - HEIGHT) as i32;
        if was_shown && y < 0 {
            self.shown_until = 0.0;
            return false;
        }
        self.shown_until = now + SHOWN_SECONDS;
        if !was_shown {
            return false;
        }
        let before = self.offset;
        self.offset = if y < TEXT_HEIGHT as i32 {
            0.0
        } else {
            let step = if x < span.width() as i32 / 2 { STEP } else { -STEP };
            (before + step).clamp(-MAX_OFFSET, MAX_OFFSET)
        };
        self.offset != before
    }

    pub fn draw(&self, tile: &mut Image, background: Pixel, text: Pixel) {
        let font = font::small();
        let (width, top) = (tile.width, tile.height - HEIGHT);
        tile.rect(0, top as i32, width as i32, HEIGHT as i32, mix(background, text, 12));
        let seconds = format!("{:.2}", self.offset.abs());
        let state = if self.offset > 0.0 {
            fill("{} s sooner", &[&seconds])
        } else if self.offset < 0.0 {
            fill("{} s later", &[&seconds])
        } else {
            tr("On time").into()
        };
        tile.paste(&font.centered(&font.cut(&state, width), width, TEXT_HEIGHT, text, CLEAR), 0, top);
        let button = (width - 3 * SPACE) / 2;
        for (i, label) in [tr("Sooner"), tr("Later")].into_iter().enumerate() {
            let (x, y) = (SPACE + i * (button + SPACE), top + TEXT_HEIGHT);
            let color = mix(background, text, 28);
            tile.pill(x as i32, y as i32, button as i32, BUTTON_HEIGHT as i32, color);
            let label = font.centered(&font.cut(label, button), button, BUTTON_HEIGHT, text, CLEAR);
            tile.paste(&label, x, y);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_of_the_file() {
        for (text, offset) in [("0.75", 0.75), ("-1.5", -1.5), ("99", 10.0), ("nan", 0.0), ("yes", 0.0)] {
            assert_eq!(Timing::parse(Some(text)).offset, offset, "{text}");
        }
        assert_eq!(Timing::parse(None).offset, 0.0);
    }

    #[test]
    fn touching_it() {
        let (span, mut timing) = (Span::new(3, 1), Timing::default());
        let bottom = span.height() as i32 - 10;
        let right = span.width() as i32 - 10;
        assert!(!timing.tap(span, 10, bottom, 1.0) && timing.is_shown(2.0)); // it only shows them
        assert!(timing.tap(span, 10, bottom, 2.0) && timing.tap(span, 10, bottom, 3.0));
        assert_eq!(timing.offset, 0.5);
        assert!(timing.tap(span, right, bottom, 4.0) && timing.offset == 0.25);
        let middle = (span.height() - HEIGHT) as i32 + 5;
        assert!(timing.tap(span, right, middle, 5.0) && timing.offset == 0.0);
        assert!(!timing.tap(span, right, 5, 6.0) && !timing.is_shown(6.0));
        assert!(!timing.tap(span, right, bottom, 20.0) && !timing.is_shown(26.0));
    }
}
