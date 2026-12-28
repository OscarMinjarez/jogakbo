//! A cat that dances to the music, each style in its own way, sleeps at night, opens an umbrella when it
//! rains, and likes to be petted. Where it lives changes with the weather, the season and the holidays.
mod art;
mod calendar;
mod cat;
mod dance;
mod scenery;
mod wardrobe;

use super::hearts::draw_hearts;
use super::music::Style;
use super::weather::Kind;
use super::{draw_footer, Music, Pc, Weather};
use crate::config::Config;
use crate::graphics::{font, theme, Font, Image, Pixel, Span, RED};
use crate::lang::tr;
use calendar::{Date, Holiday, Holidays, Season};
use dance::Show;
use scenery::{festive_hat, Outside, Spot};
use std::rc::Rc;
use wardrobe::Hat;

pub use sheet::sheet;
mod sheet;

/// Fat pixels from the top of the drawing to the ground, and size of the usual drawing.
const GROUND_Y: i32 = 47;
const USUAL_WIDTH: i32 = 116;
const USUAL_HEIGHT: i32 = 54;

pub struct Pet {
    font: Rc<Font>,
    holidays: Holidays,
    /// Where the seasons are the other way around.
    is_south: bool,
}

/// Drawing where the cat lives, with the corner of its usual space.
struct Scene {
    image: Image,
    left: i32,
    top: i32,
    outside: Outside,
}

impl Pet {
    pub fn new(config: &Config) -> Pet {
        Pet {
            font: font::small(),
            holidays: Holidays::parse(config.get("holidays")),
            is_south: config.get("hemisphere") == Some("south"),
        }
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
        let mut scene = Scene::new(span, step, self.outside(now, weather, pc));
        let text = if let Some(poked) = poked {
            scene.pet(poked)
        } else if is_dancing {
            scene.dance(step, music.style(), music.color())
        } else if !(7..22).contains(&hour) {
            scene.sleep(step / 2)
        } else {
            scene.walk(step / 2)
        };
        Some(scene.into_tile(span, &self.font, text))
    }

    fn outside(&self, now: f64, weather: &Weather, pc: &Pc) -> Outside {
        let date = Date::from_days(pc.day(now));
        let usual = (Kind::Clear, (7..19).contains(&pc.hour(now)));
        let (kind, is_day) = weather.current(now).unwrap_or(usual);
        Outside { kind, is_day, season: Season::at(date, self.is_south), holiday: self.holidays.at(date) }
    }
}

impl Scene {
    fn new(span: Span, step: i32, outside: Outside) -> Scene {
        let size = span.art(2);
        Scene {
            image: scenery::draw(outside, step / 2, size.width, size.height),
            left: (size.width as i32 - USUAL_WIDTH) / 2,
            top: size.height as i32 - USUAL_HEIGHT,
            outside,
        }
    }

    fn into_tile(self, span: Span, font: &Font, text: &str) -> Image {
        let mut tile = Image::new(span.width(), span.height(), theme().ground);
        tile.paste(&self.image.upscale(span.art(2).scale), 0, 0);
        draw_footer(&mut tile, font, text, theme().text);
        tile
    }

    fn is_wet(&self) -> bool {
        self.outside.kind.is_wet()
    }

    /// For the holiday or, if there is none, for the cold.
    fn dress(&mut self, head: cat::Head) {
        let hat = self.outside.holiday.map(festive_hat);
        if let Some(hat) = hat {
            hat.draw(&mut self.image, head, RED);
        } else if self.outside.season == Season::Winter {
            wardrobe::draw_scarf(&mut self.image, head, RED);
        }
    }
}

/// Each one draws the cat and returns what it is doing.
impl Scene {
    fn pet(&mut self, poked: i32) -> &'static str {
        let (x, y) = (self.left + 52, self.top + GROUND_Y + 2);
        let head = cat::draw_petted(&mut self.image, x, y, poked);
        self.dress(head);
        if self.is_wet() {
            cat::draw_umbrella(&mut self.image, x + 6, self.top + 14, 6);
        }
        draw_hearts(&mut self.image, x + 5, y - 28, poked);
        tr("Purring")
    }

    fn dance(&mut self, step: i32, style: Option<Style>, song: Pixel) -> &'static str {
        let show = Show::new(style);
        if show.stage.is_at_night() && self.outside.is_day {
            self.outside.is_day = false;
            let (width, height) = (self.image.width, self.image.height);
            self.image = scenery::draw(self.outside, step / 2, width, height);
        }
        let spot = Spot { center: self.left + USUAL_WIDTH / 2, ground: self.top + GROUND_Y };
        let pose = show.pose(step);
        let mut outfit = show.outfit;
        // the hat of the holiday, unless the music has its own
        if let Some(holiday) = self.outside.holiday.filter(|_| outfit.hat == Hat::Headphones) {
            outfit.hat = festive_hat(holiday);
        }
        show.stage.draw(&mut self.image, spot, step);
        if self.is_wet() {
            cat::draw_umbrella(&mut self.image, spot.center + pose.across, self.top + 6, 20);
        }
        show.rising.draw(&mut self.image, spot.center, self.top, step);
        dance::draw(&mut self.image, (spot.center - 6, spot.ground + 2), &pose, &outfit, step, song);
        style.map_or(tr("Dancing"), Style::name)
    }

    fn sleep(&mut self, step: i32) -> &'static str {
        let (left, top) = (self.left, self.top);
        cat::draw_sleeper(&mut self.image, left + 46, top + GROUND_Y + 2, step);
        if self.is_wet() {
            cat::draw_umbrella(&mut self.image, left + 57, top + 20, 24);
        }
        tr("Sleeping")
    }

    /// Back and forth, resting at each end.
    fn walk(&mut self, step: i32) -> &'static str {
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
        let head = cat::draw_walker(&mut self.image, x, self.top + GROUND_Y + 2, pose);
        self.dress(head);
        if self.is_wet() {
            cat::draw_umbrella(&mut self.image, x + if is_back { 6 } else { 21 }, self.top + 16, 12);
            return tr("Under the umbrella");
        }
        if is_walking {
            tr("Strolling")
        } else {
            self.outside.holiday.map_or(tr("Resting"), Holiday::greeting)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// In any place and moment, also with nothing but the smallest tile or a very large one.
    #[test]
    fn all_of_them_can_be_drawn() {
        for (columns, rows) in [(1, 1), (2, 1), (1, 3), (4, 3)] {
            let span = Span::new(columns, rows);
            for step in (0..200).step_by(7) {
                for (i, style) in Style::ALL.into_iter().enumerate() {
                    let holiday = Holiday::ALL.get(i).copied();
                    let kind = if i % 2 == 0 { Kind::Rain } else { Kind::Clear };
                    let outside = Outside { kind, is_day: i % 3 == 0, season: Season::Autumn, holiday };
                    assert!(!Scene::new(span, step, outside).dance(step, Some(style), RED).is_empty());
                    Scene::new(span, step, outside).walk(step);
                }
            }
        }
    }
}
