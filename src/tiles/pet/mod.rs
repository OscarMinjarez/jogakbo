//! A cat that dances to the music, sleeps at night, opens an umbrella when it rains, and
//! likes to be petted.
mod cat;
mod landscape;

use super::hearts::draw_hearts;
use super::weather::{sky::DROP, Kind};
use super::{draw_footer, Music, Pc, Weather};
use crate::graphics::{font, theme, Font, Image, Pixel, Span, GREEN, YELLOW};
use crate::lang::tr;
use std::rc::Rc;

/// Fat pixels from the top of the drawing to the ground, and size of the usual drawing.
const GROUND_Y: i32 = 47;
const USUAL_WIDTH: i32 = 116;
const USUAL_HEIGHT: i32 = 54;

pub struct Pet {
    font: Rc<Font>,
}

/// Drawing where the cat lives, with the corner of its usual space.
struct Stage {
    image: Image,
    left: i32,
    top: i32,
}

impl Pet {
    pub fn new() -> Pet {
        Pet { font: font::small() }
    }

    /// poked: steps since it was touched.
    /// None: nothing changes in this step (it only runs at full speed while dancing or petted).
    pub fn render(
        &self,
        span: Span,
        step: i32,
        now: f64,
        (music, weather, pc): (&Music, &Weather, &Pc),
        poked: Option<i32>,
    ) -> Option<Image> {
        let is_dancing = music.is_playing();
        if !is_dancing && poked.is_none() && step % 2 == 1 {
            return None;
        }
        let hour = pc.hour(now);
        let (kind, is_day) = weather.current(now).unwrap_or((Kind::Clear, (7..19).contains(&hour)));

        let size = span.art(2);
        let mut stage = Stage {
            image: landscape::draw(kind, is_day, step / 2, size.width, size.height),
            left: (size.width as i32 - USUAL_WIDTH) / 2,
            top: size.height as i32 - USUAL_HEIGHT,
        };
        let text = if let Some(poked) = poked {
            stage.pet(poked, kind.is_wet())
        } else if is_dancing {
            stage.dance(step, music.color(), kind.is_wet())
        } else if !(7..22).contains(&hour) {
            stage.sleep(step / 2, kind.is_wet())
        } else {
            stage.walk(step / 2, kind.is_wet())
        };

        let mut tile = Image::new(span.width(), span.height(), theme().ground);
        tile.paste(&stage.image.enlarge(size.scale), 0, 0);
        draw_footer(&mut tile, &self.font, text, theme().text);
        Some(tile)
    }
}

/// Each one draws the cat and returns what it is doing.
impl Stage {
    fn pet(&mut self, poked: i32, wet: bool) -> &'static str {
        let (x, y) = (self.left + 52, self.top + GROUND_Y + 2);
        cat::draw_petted(&mut self.image, x, y, poked);
        if wet {
            cat::draw_umbrella(&mut self.image, x + 6, self.top + 14, 6);
        }
        draw_hearts(&mut self.image, x + 5, y - 28, poked);
        tr("Purring")
    }

    fn dance(&mut self, step: i32, color: Pixel, wet: bool) -> &'static str {
        let (left, top) = (self.left, self.top);
        cat::draw_dancer(&mut self.image, left + 52, top + GROUND_Y + 2, step, color);
        self.draw_notes(step);
        if wet {
            cat::draw_umbrella(&mut self.image, left + 58, top + 14, 6);
        }
        tr("Dancing")
    }

    /// Musical notes that go up and away.
    fn draw_notes(&mut self, step: i32) {
        for (i, color) in [YELLOW, GREEN, cat::PINK, DROP].into_iter().enumerate() {
            let rise = (step + i as i32 * 10) % 40;
            let x = self.left + if i % 2 == 0 { 40 - rise / 4 } else { 72 + rise / 4 };
            let y = self.top + 34 - rise * 3 / 4;
            self.image.rect(x, y + 4, 3, 2, color);
            self.image.rect(x + 2, y, 1, 5, color);
            self.image.rect(x + 3, y, 2, 2, color);
        }
    }

    fn sleep(&mut self, step: i32, wet: bool) -> &'static str {
        let (left, top) = (self.left, self.top);
        cat::draw_sleeper(&mut self.image, left + 46, top + GROUND_Y + 2, step);
        if wet {
            cat::draw_umbrella(&mut self.image, left + 57, top + 20, 24);
        }
        tr("Sleeping")
    }

    /// Back and forth, resting at each end.
    fn walk(&mut self, step: i32, wet: bool) -> &'static str {
        const REST_STEPS: i32 = 20;
        let distance = (self.image.width as i32 - 62).max(8);
        let trip = distance + REST_STEPS;
        let moment = step % (2 * trip);
        let is_back = moment >= trip;
        let moment = moment % trip;
        let is_walking = moment < distance;
        let moved = moment.min(distance);
        let start = if self.image.width as i32 > 80 { 26 } else { 14 };
        let x = if is_back { start + distance - moved } else { start + moved };

        let pose = cat::Walk {
            facing_right: !is_back,
            step: is_walking.then_some(step % 2),
            tail: step / 3 % 2,
            eyes_open: step % 13 != 0,
        };
        cat::draw_walker(&mut self.image, x, self.top + GROUND_Y + 2, pose);
        if wet {
            cat::draw_umbrella(&mut self.image, x + if is_back { 6 } else { 21 }, self.top + 16, 12);
            return tr("Under the umbrella");
        }
        if is_walking {
            tr("Strolling")
        } else {
            tr("Resting")
        }
    }
}
