//! A cat that dances to the music, each style in its own way, sleeps at night, opens an umbrella when it
//! rains, and likes to be petted. Where it lives changes with the weather, the season and the holidays.
mod art;
mod calendar;
mod cat;
mod dance;
mod face;
mod game;
mod reactions;
mod scenery;
mod wardrobe;

use super::hearts::draw_hearts;
use super::music::{Company, Moment, Part, Signature, Style};
use super::weather::Kind;
use super::{draw_footer, Music, Pc, Weather};
use crate::config::Config;
use crate::graphics::{font, theme, Font, Image, Pixel, Span, RED};
use crate::lang::tr;
use calendar::{Date, Holiday, Holidays, Season};
use dance::{troupe, Act, Show};
use face::{Eyes, Head};
use reactions::Reactions;
use scenery::{festive_hat, Outside, Rising, Spot, Stage};
use std::rc::Rc;
use wardrobe::Hat;

pub use sheet::sheet;
mod sheet;

/// Fat pixels from the top of the drawing to the ground, and size of the usual drawing.
const GROUND_Y: i32 = 47;
const USUAL_WIDTH: i32 = 116;
const USUAL_HEIGHT: i32 = 54;
/// How many times the lights and the decoration change in each beat.
const SHOW_STEPS_PER_BEAT: f64 = 2.0;

/// How many seconds later another image is needed, if there is a pose for each beat of the song.
pub fn until_next_image((signature, part): (Signature, Part)) -> Option<f64> {
    let Part::At(at) = part else { return None };
    Some(dance::choreography(signature)?.until_next_image(at))
}

pub struct Pet {
    font: Rc<Font>,
    holidays: Holidays,
    /// Where the seasons are the other way around.
    is_south: bool,
    reactions: Reactions,
}

/// What the cat dances.
struct Performance {
    moment: Moment,
    style: Option<Style>,
    /// Color of the song.
    color: Pixel,
    company: Company,
    /// If the song has its own dance, and which part of it this is.
    signature: Option<(Signature, Part)>,
    /// What it does instead, and since how many seconds ago.
    act: Option<(Act, f64)>,
    /// With lights and confetti.
    is_party: bool,
    /// How many times in a row somebody touched it with the beat, and if they are enough to show off.
    hits: u32,
    is_showing_off: bool,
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
            reactions: Reactions::default(),
        }
    }

    /// Notices what changes in the music.
    pub fn follow(&mut self, music: &Music, now: f64) {
        self.reactions.follow(music, now);
    }

    /// While it dances, somebody can touch it with the beat. False if it is only petted.
    pub fn tap(&mut self, moment: &Moment, now: f64) -> bool {
        self.reactions.tap(moment, now)
    }

    fn performance(&self, music: &Music, now: f64) -> Performance {
        Performance {
            company: music.company(),
            signature: music.signature(now),
            act: self.reactions.act(music.remaining(now), now),
            is_party: self.reactions.is_party(now),
            hits: self.reactions.game.hits(now),
            is_showing_off: self.reactions.game.is_showing_off(now),
            ..Performance::usual(music.moment(now), music.style(), music.color())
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
        let text: String = if let Some(poked) = poked {
            scene.pet(poked).into()
        } else if is_dancing {
            scene.dance(step, &self.performance(music, now))
        } else if !(7..22).contains(&hour) {
            scene.sleep(step / 2).into()
        } else {
            scene.walk(step / 2).into()
        };
        Some(scene.into_tile(span, &self.font, &text))
    }

    fn outside(&self, now: f64, weather: &Weather, pc: &Pc) -> Outside {
        let date = Date::from_days(pc.day(now));
        let usual = (Kind::Clear, (7..19).contains(&pc.hour(now)));
        let (kind, is_day) = weather.current(now).unwrap_or(usual);
        Outside {
            kind,
            is_day,
            season: Season::at(date, self.is_south),
            holiday: self.holidays.at(date),
            has_garden: true,
        }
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
    fn dress(&mut self, head: Head) {
        let hat = self.outside.holiday.map(festive_hat);
        if let Some(hat) = hat {
            hat.draw(&mut self.image, head, RED);
        } else if self.outside.season == Season::Winter {
            wardrobe::draw_scarf(&mut self.image, head, RED);
        }
    }
}

impl Performance {
    /// Of one cat, without anything special.
    fn usual(moment: Moment, style: Option<Style>, color: Pixel) -> Performance {
        Performance {
            moment,
            style,
            color,
            company: Company::Alone,
            signature: None,
            act: None,
            is_party: false,
            hits: 0,
            is_showing_off: false,
        }
    }

    fn title(&self) -> String {
        match self.act {
            Some((Act::Welcome, _)) => tr("My favorite!").into(),
            _ if self.hits > 1 => format!("{} x{}", tr("Combo"), self.hits),
            _ => self.style.map_or(tr("Dancing"), Style::name).into(),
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

    fn dance(&mut self, step: i32, performance: &Performance) -> String {
        let moment = &performance.moment;
        let mut show = Show::new(performance.style.or(performance.signature.map(|(song, _)| song.style())));
        if let Some((signature, part)) = performance.signature {
            show = show.with_signature(signature, part, moment);
        }
        if performance.is_party {
            show.rising = Rising::Confetti;
            if show.stage == Stage::Outdoors {
                show.stage = Stage::Lights(b'M', b'Y');
            }
        }
        if performance.is_showing_off {
            show.rising = Rising::Stars;
            show.outfit.has_shades = true;
        }
        // the hat of the holiday, unless the music has its own
        if let Some(holiday) = self.outside.holiday.filter(|_| show.outfit.hat == Hat::Headphones) {
            show.outfit.hat = festive_hat(holiday);
        }
        self.prepare(&show, step);
        let spot = Spot { center: self.left + USUAL_WIDTH / 2, ground: self.top + GROUND_Y };
        // from here on, everything follows the song
        let step = (moment.beats * SHOW_STEPS_PER_BEAT) as i32;
        show.stage.draw(&mut self.image, spot, self.outside.is_day, step);
        show.rising.draw(&mut self.image, spot.center, self.top, step);
        self.draw_troupe(&show, spot, step, performance);
        performance.title()
    }

    /// Another place, if the show is not in the usual one.
    fn prepare(&mut self, show: &Show, step: i32) {
        let is_too_bright = show.stage.is_at_night() && self.outside.is_day;
        if is_too_bright || show.stage.hides_garden() {
            self.outside.is_day &= !is_too_bright;
            self.outside.has_garden = !show.stage.hides_garden();
            let (width, height) = (self.image.width, self.image.height);
            self.image = scenery::draw(self.outside, step / 2, width, height);
        }
    }

    fn draw_troupe(&mut self, show: &Show, spot: Spot, step: i32, performance: &Performance) {
        let members = troupe(performance.company, self.image.width);
        for member in &members {
            let moment = &performance.moment;
            let voice = member.voice(moment.voice, moment.line, members.len());
            let pose = show.pose(&Moment { voice, ..*moment }, performance.act, member.number);
            let costume = performance.signature.and_then(|(song, _)| dance::costume(song, member.number));
            let mut outfit = costume.unwrap_or(show.outfit);
            outfit.has_shades |= show.outfit.has_shades;
            let center = spot.center + member.across;
            let ground = spot.ground + 2 - member.behind;
            if self.is_wet() {
                cat::draw_umbrella(&mut self.image, center + pose.across, self.top + 6, 20);
            }
            let before = self.image.clone();
            let color = performance.color;
            dance::draw(&mut self.image, (center - 6, ground), &pose, &outfit, (step, voice), color);
            member.dye(&mut self.image, &before);
            if let Some(part) = show.sign(member.number) {
                dance::draw_sign(&mut self.image, (center, ground), part);
            }
        }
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
            eyes: if step % 13 == 0 { Eyes::Closed } else { Eyes::Open },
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
    use crate::tiles::music::{Energy, Mouth, Voice};

    /// In any place and moment, also with nothing but the smallest tile or a very large one.
    #[test]
    fn all_of_them_can_be_drawn() {
        for (columns, rows) in [(1, 1), (2, 1), (1, 3), (4, 3)] {
            let span = Span::new(columns, rows);
            for step in (0..200).step_by(7) {
                for (i, style) in Style::ALL.into_iter().enumerate() {
                    let energy = [Energy::Calm, Energy::Normal, Energy::Wild][i % 3];
                    let voice = [Voice::Unknown, Voice::Quiet, Voice::Holding(Mouth::Wide)][i % 3];
                    let moment = Moment {
                        beats: f64::from(step) * 0.4,
                        seconds_per_beat: 0.5,
                        energy,
                        voice,
                        line: i,
                    };
                    let act = [Act::Leap, Act::Bow, Act::Welcome, Act::Spin].get(i % 5).copied();
                    let performance = Performance {
                        company: [Company::Alone, Company::Duet, Company::Group][i % 3],
                        act: act.map(|act| (act, f64::from(step) * 0.02)),
                        is_party: i % 2 == 0,
                        hits: i as u32 % 7,
                        is_showing_off: i % 7 > 3,
                        ..Performance::usual(moment, Some(style), RED)
                    };
                    let holiday = Holiday::ALL.get(i).copied();
                    let kind = if i % 2 == 0 { Kind::Rain } else { Kind::Clear };
                    let outside = Outside {
                        kind,
                        is_day: i % 3 == 0,
                        season: Season::Autumn,
                        holiday,
                        has_garden: true,
                    };
                    assert!(!Scene::new(span, step, outside).dance(step, &performance).is_empty());
                    Scene::new(span, step, outside).walk(step);
                }
            }
        }
    }
}
