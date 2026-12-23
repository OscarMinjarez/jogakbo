//! Where the cat lives: the sky of right now, a tree and the ground.
use super::{GROUND_Y, USUAL_HEIGHT, USUAL_WIDTH};
use crate::graphics::{rgb, Image, GRAY, TEXT, WHITE, YELLOW};
use crate::tiles::weather::sky::{
    draw_cloud, draw_disc, draw_sun_or_moon, round, sky_color, CLOUD, DARK_CLOUD, DROP,
};
use crate::tiles::weather::Kind;

pub fn draw(kind: Kind, is_day: bool, step: i32, width: usize, height: usize) -> Image {
    let mut image = Image::new(width, height, sky_color(kind, is_day));
    let top = height as i32 - USUAL_HEIGHT;
    if kind.shows_sun() && !is_day {
        draw_stars(&mut image, step);
    }
    if kind.shows_sun() {
        draw_sun_or_moon(&mut image, width as i32 - 17, 13 + top / 3, is_day, step, false);
    }
    if kind != Kind::Clear {
        draw_clouds(&mut image, kind, step);
    }
    draw_ground(&mut image, kind, is_day, top + GROUND_Y);
    draw_tree(&mut image, is_day, top + GROUND_Y);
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

fn draw_ground(image: &mut Image, kind: Kind, is_day: bool, y: i32) {
    let (ground, edge) = match (kind, is_day) {
        (Kind::Snow, _) => (0x9fb0c0, 0xecf5fb),
        (_, true) => (0x3f6b45, 0x5b9160),
        (_, false) => (0x23402c, 0x33583d),
    };
    let (width, height) = (image.width as i32, image.height as i32);
    image.rect(0, y, width, height, rgb(ground));
    image.rect(0, y, width, 1, rgb(edge));
}

fn draw_tree(image: &mut Image, is_day: bool, ground: i32) {
    let leaves = rgb(if is_day { 0x4f8a57 } else { 0x2b4d35 });
    image.rect(9, ground - 14, 3, 15, rgb(0x6b4a35));
    draw_disc(image, 10, ground - 23, 7, leaves);
    draw_disc(image, 5, ground - 18, 5, leaves);
    draw_disc(image, 15, ground - 18, 5, leaves);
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
