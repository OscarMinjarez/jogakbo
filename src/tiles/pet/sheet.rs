//! All the dances and all the holidays, side by side.
use super::calendar::{Holiday, Season};
use super::{Outside, Performance, Pet, Scene};
use crate::config::Config;
use crate::graphics::{Image, Span, BLACK, PINK};
use crate::tiles::music::{Energy, Moment, Style, Voice, USUAL_TEMPO};
use crate::tiles::weather::Kind;

const COLUMNS: usize = 8;
const SPACE: usize = 6;
const STEP_SECONDS: f64 = 0.2;

/// step: the moment of the dances.
pub fn sheet(step: i32) -> Image {
    let (span, pet) = (Span::new(1, 1), Pet::new(&Config::default()));
    let outside =
        |season, holiday| Outside { kind: Kind::Clear, is_day: true, season, holiday, has_garden: true };
    let mut tiles = vec![];
    for style in [None].into_iter().chain(Style::ALL.map(Some)) {
        let mut scene = Scene::new(span, step, outside(Season::Summer, None));
        let text = scene.dance(step, &Performance::usual(moment(step, style), style, PINK));
        tiles.push(scene.into_tile(span, &pet.font, &text));
    }
    let seasons =
        [Season::Spring, Season::Summer, Season::Autumn, Season::Winter].map(|season| (season, None));
    let holidays = Holiday::ALL.map(|holiday| (usual_season(holiday), Some(holiday)));
    for (season, holiday) in seasons.into_iter().chain(holidays) {
        let mut scene = Scene::new(span, step, outside(season, holiday));
        let text = scene.walk(step);
        tiles.push(scene.into_tile(span, &pet.font, holiday.map_or(text, Holiday::greeting)));
    }
    let (width, height) = (span.width() + SPACE, span.height() + SPACE);
    let mut sheet = Image::new(width * COLUMNS, height * tiles.len().div_ceil(COLUMNS), BLACK);
    for (i, tile) in tiles.iter().enumerate() {
        sheet.paste(tile, i % COLUMNS * width, i / COLUMNS * height);
    }
    sheet
}

fn moment(step: i32, style: Option<Style>) -> Moment {
    let seconds_per_beat = 60.0 / style.map_or(USUAL_TEMPO, Style::usual_tempo);
    let beats = f64::from(step) * STEP_SECONDS / seconds_per_beat;
    Moment { beats, seconds_per_beat, energy: Energy::Normal, voice: Voice::Unknown, line: 0 }
}

fn usual_season(holiday: Holiday) -> Season {
    match holiday {
        Holiday::Children | Holiday::Mothers => Season::Spring,
        Holiday::Independence => Season::Summer,
        Holiday::Hangul | Holiday::Chuseok | Holiday::Halloween | Holiday::DayOfTheDead => Season::Autumn,
        _ => Season::Winter,
    }
}
