//! Where the cat lives: the sky of right now, a tree and the ground.
use super::super::calendar::{Holiday, Season};
use super::super::{GROUND_Y, USUAL_HEIGHT, USUAL_WIDTH};
use super::{festivity, plants};
use crate::graphics::{rgb, Image, GRAY, TEXT, WHITE, YELLOW};
use crate::tiles::weather::sky::{draw_cloud, draw_sun_or_moon, round, sky_color, CLOUD, DARK_CLOUD, DROP};
use crate::tiles::weather::Kind;

/// How it is right now.
#[derive(Clone, Copy)]
pub struct Outside {
    pub kind: Kind,
    pub is_day: bool,
    pub season: Season,
    pub holiday: Option<Holiday>,
    /// The tree and what there is on the ground.
    pub has_garden: bool,
}

pub fn draw(outside: Outside, step: i32, width: usize, height: usize) -> Image {
    let Outside { kind, is_day, holiday, has_garden, .. } = outside;
    let mut image = Image::new(width, height, sky_color(kind, is_day));
    let top = height as i32 - USUAL_HEIGHT;
    if kind.shows_sun() && !is_day {
        draw_stars(&mut image, step);
    }
    if kind.shows_sun() {
        draw_sun_or_moon(&mut image, width as i32 - 17, 13 + top / 3, is_day, step, false);
    }
    if let Some(holiday) = holiday {
        festivity::draw_sky(&mut image, holiday, step);
    }
    if kind != Kind::Clear {
        draw_clouds(&mut image, kind, step);
    }
    draw_ground(&mut image, outside, top + GROUND_Y);
    if has_garden {
        draw_garden(&mut image, outside, top + GROUND_Y, step);
    }
    match kind {
        Kind::Rain | Kind::Drizzle => draw_rain(&mut image, kind, step),
        Kind::Storm => {
            draw_rain(&mut image, kind, step);
            if matches!(step % 24, 0 | 2) {
                draw_lightning(&mut image);
            }
        }
        Kind::Snow => draw_snow(&mut image, step),
        Kind::Fog => draw_mist(&mut image, top, step),
        _ => {}
    }
    image
}

fn draw_garden(image: &mut Image, outside: Outside, ground: i32, step: i32) {
    let Outside { is_day, season, holiday, .. } = outside;
    if !festivity::replaces_tree(holiday) {
        plants::draw_tree(image, season, is_day, ground);
    }
    match holiday {
        Some(holiday) => festivity::draw_things(image, holiday, ground, step),
        None => plants::draw_details(image, season, is_day, ground, step),
    }
}

fn draw_stars(image: &mut Image, step: i32) {
    let width = image.width as i32;
    for i in 0..14 * width / USUAL_WIDTH {
        let color = if (step / 4 + i) % 5 == 0 { GRAY } else { TEXT };
        image.dot(4 + i * 37 % (width - 7), 3 + i * 11 % 27, color);
    }
}

/// They drift slowly.
fn draw_clouds(image: &mut Image, kind: Kind, step: i32) {
    let width = image.width as i32;
    let (color, shade) = match kind {
        Kind::Partly => (CLOUD, DARK_CLOUD),
        Kind::Snow => (CLOUD, GRAY),
        _ => (DARK_CLOUD, GRAY),
    };
    let count = if kind == Kind::Partly { 2 } else { 3 };
    for (i, y) in [(0, 3), (1, 8), (2, 1)].into_iter().take(count) {
        let x = (step / 6 + i * 52) % (width + 40) - 32;
        draw_cloud(image, x, y, color, shade);
    }
}

fn draw_ground(image: &mut Image, outside: Outside, y: i32) {
    let (ground, edge) = if outside.kind == Kind::Snow {
        (rgb(0x9fb0c0), rgb(0xecf5fb))
    } else {
        plants::ground(outside.season, outside.is_day)
    };
    let (width, height) = (image.width as i32, image.height as i32);
    image.rect(0, y, width, height, ground);
    image.rect(0, y, width, 1, edge);
}

fn draw_rain(image: &mut Image, kind: Kind, step: i32) {
    let (width, depth) = (image.width as i32, image.height as i32 - 18);
    let (usual_count, length) = if kind == Kind::Drizzle { (12, 2) } else { (24, 4) };
    let count = usual_count * width / USUAL_WIDTH;
    for i in 0..count {
        let fall = (step * 3 + i * 17) % depth;
        image.rect(i * width / count + 3 - fall / 9, 14 + fall, 1, length, DROP);
    }
}

fn draw_lightning(image: &mut Image) {
    let x = image.width as i32 * 72 / USUAL_WIDTH;
    for i in 0..12 {
        let bend = if i > 5 { 4 } else { 0 };
        image.rect(x - i / 2 + bend, 14 + i, 2, 1, YELLOW);
    }
}

fn draw_snow(image: &mut Image, step: i32) {
    let (width, depth) = (image.width as i32, image.height as i32 - 6);
    for i in 0..18 * width / USUAL_WIDTH {
        let sway = round(2.0 * (step as f64 * 0.2 + i as f64).sin());
        image.dot((i * 31 + sway).rem_euclid(width), (step / 2 + i * 13) % depth, WHITE);
    }
}

fn draw_mist(image: &mut Image, top: i32, step: i32) {
    let width = image.width as i32;
    for i in 0..5 {
        let sway = round(4.0 * (step as f64 * 0.1 + i as f64 * 1.6).sin());
        image.rect(sway + i % 2 * 14 - 4, top + 14 + i * 7, width - 12, 1, DARK_CLOUD);
    }
}
