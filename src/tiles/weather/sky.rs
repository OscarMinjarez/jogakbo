//! The drawings of the sky, in fat pixels.
use super::Kind;
use crate::graphics::{rgb, Image, Pixel, ART_WIDTH, GRAY, TEXT, WHITE, YELLOW};
use std::f64::consts::PI;

/// The least it needs.
pub const SKY_HEIGHT: usize = 33;

pub const CLOUD: Pixel = rgb(0xdfe6ec);
pub const DARK_CLOUD: Pixel = rgb(0x9aa7b4);
pub const DROP: Pixel = rgb(0x6db3f2);
pub const SUN: Pixel = rgb(0xf7c948);
pub const MOON: Pixel = rgb(0xe8e4d0);
pub const SMILE: Pixel = rgb(0x9a6a10);

/// poked: steps since it was touched. Everything moves faster and jumps.
pub fn draw(kind: Kind, is_day: bool, step: i32, poked: Option<i32>, width: usize, height: usize) -> Image {
    let mut image = Image::new(width, height, sky_color(kind, is_day));
    let step = poked.map_or(step, |poked| step + poked * 3);
    let jump = poked.map_or(0, |poked| [0, 2, 4, 2][poked as usize % 4]);
    if kind.shows_sun() && !is_day {
        draw_stars(&mut image, step);
        if let Some(poked) = poked {
            draw_shooting_star(&mut image, poked);
        }
    }
    // the drawing is made for the smallest size: in the rest, it goes in the middle
    let left = (width - ART_WIDTH) as i32 / 2;
    let top = (height - SKY_HEIGHT) as i32 / 2 - jump;
    let sway = round(2.0 * (step as f64 * 0.12).sin());
    match kind {
        Kind::Clear => draw_sun_or_moon(&mut image, left + 28, top + 16, is_day, step, poked.is_some()),
        Kind::Partly => {
            draw_sun_or_moon(&mut image, left + 36, top + 12, is_day, step, poked.is_some());
            draw_cloud(&mut image, left + 9 + sway, top + 14 + 2 * jump, CLOUD, DARK_CLOUD);
        }
        Kind::Cloudy => {
            draw_cloud(&mut image, left + 24 - sway, top + 5 + 2 * jump, DARK_CLOUD, GRAY);
            draw_cloud(&mut image, left + 6 + sway, top + 13, CLOUD, DARK_CLOUD);
        }
        Kind::Fog => {
            draw_cloud(&mut image, left + 14, top + 2, DARK_CLOUD, GRAY);
            draw_mist(&mut image, left, top, step);
        }
        Kind::Snow => {
            draw_cloud(&mut image, left + 14, top + 2, CLOUD, GRAY);
            draw_snow(&mut image, left, top, step);
        }
        Kind::Drizzle => {
            draw_cloud(&mut image, left + 14 + sway, top + 2, DARK_CLOUD, GRAY);
            draw_drops(&mut image, left, top, step, 5, 6, 2);
        }
        Kind::Rain | Kind::Storm => {
            draw_cloud(&mut image, left + 14, top + 2, DARK_CLOUD, GRAY);
            draw_drops(&mut image, left, top, step, 8, 3, 4);
            let flashes = matches!(step % 14, 0 | 1 | 3);
            if kind == Kind::Storm && (flashes || poked.is_some_and(|poked| poked % 3 != 2)) {
                draw_lightning(&mut image, left, top);
            }
        }
    }
    image
}

pub fn sky_color(kind: Kind, is_day: bool) -> Pixel {
    rgb(match (kind.shows_sun(), is_day) {
        (true, true) => 0x2b5a84,
        (true, false) => 0x10172b,
        (false, true) => 0x39424d,
        (false, false) => 0x1a2029,
    })
}

pub fn round(value: f64) -> i32 {
    value.round_ties_even() as i32
}

pub fn draw_disc(image: &mut Image, center_x: i32, center_y: i32, radius: i32, color: Pixel) {
    draw_cut_disc(image, center_x, center_y, radius, color, |_, _| false);
}

/// Without the points for which cut is true; they are measured from the center.
fn draw_cut_disc(
    image: &mut Image,
    center_x: i32,
    center_y: i32,
    radius: i32,
    color: Pixel,
    cut: impl Fn(i32, i32) -> bool,
) {
    for y in -radius..=radius {
        for x in -radius..=radius {
            let inside = 10 * (x * x + y * y) <= 10 * radius * radius + 6 * radius;
            if inside && !cut(x, y) {
                image.dot(center_x + x, center_y + y, color);
            }
        }
    }
}

pub fn draw_cloud(image: &mut Image, x: i32, y: i32, color: Pixel, shade: Pixel) {
    draw_disc(image, x + 6, y + 8, 4, color);
    draw_disc(image, x + 13, y + 5, 6, color);
    draw_disc(image, x + 21, y + 8, 4, color);
    image.rect(x + 3, y + 8, 22, 5, color);
    image.rect(x + 3, y + 12, 22, 1, shade);
    image.rect(x + 6, y + 11, 8, 1, shade);
}

/// When it is touched, the sun smiles and its rays grow.
pub fn draw_sun_or_moon(image: &mut Image, x: i32, y: i32, is_day: bool, step: i32, poked: bool) {
    if !is_day {
        const RADIUS: i32 = 7;
        let shadow = |x: i32, y: i32| (x - 4).pow(2) + (y + 3).pow(2) <= RADIUS * RADIUS;
        return draw_cut_disc(image, x, y, RADIUS, MOON, shadow);
    }
    draw_disc(image, x, y, 6, SUN);
    let length = if poked { 5 } else { 3 };
    for ray in 0..8 {
        let start = 9 + (ray + step / 3 % 2) % 2;
        let angle = ray as f64 * PI / 4.0;
        for distance in start..start + length {
            let distance = distance as f64;
            image.dot(x + round(distance * angle.cos()), y + round(distance * angle.sin()), SUN);
        }
    }
    if poked {
        image.rect(x - 3, y - 2, 1, 2, SMILE);
        image.rect(x + 3, y - 2, 1, 2, SMILE);
        image.dot(x - 3, y + 2, SMILE);
        image.dot(x + 3, y + 2, SMILE);
        image.rect(x - 2, y + 3, 5, 1, SMILE);
    }
}

fn draw_stars(image: &mut Image, step: i32) {
    const STARS: [(i32, i32); 7] = [(6, 6), (14, 20), (45, 5), (50, 22), (38, 27), (9, 28), (24, 3)];
    for left in (0..image.width as i32).step_by(ART_WIDTH) {
        for (i, (x, y)) in STARS.into_iter().enumerate() {
            let color = if (step / 4 + i as i32) % 5 == 0 { GRAY } else { TEXT };
            image.dot(left + x, y, color);
        }
    }
}

fn draw_shooting_star(image: &mut Image, poked: i32) {
    let (x, y) = (4 + poked * 6, 2 + poked * 2);
    for i in 0..6 {
        image.dot(x - i, y - i / 3, if i < 2 { WHITE } else { GRAY });
    }
}

fn draw_mist(image: &mut Image, left: i32, top: i32, step: i32) {
    for i in 0..4 {
        let sway = round(3.0 * (step as f64 * 0.15 + i as f64 * 1.6).sin());
        let color = if i % 2 == 1 { CLOUD } else { DARK_CLOUD };
        image.rect(left + 6 + sway, top + 18 + i * 4, 44 - i % 2 * 8, 2, color);
    }
}

fn draw_snow(image: &mut Image, left: i32, top: i32, step: i32) {
    for i in 0..8 {
        let sway = round((step as f64 * 0.3 + i as f64).sin());
        let fall = (step / 2 + i * 7) % 16;
        image.rect(left + 13 + i * 4 + sway, top + 17 + fall, 2, 2, WHITE);
    }
}

fn draw_drops(image: &mut Image, left: i32, top: i32, step: i32, count: i32, space: i32, length: i32) {
    for i in 0..count {
        let fall = (step * 2 + i * 7) % 16;
        image.rect(left + 16 + i * space - fall / 5, top + 17 + fall, 1, length, DROP);
    }
}

fn draw_lightning(image: &mut Image, left: i32, top: i32) {
    const ROWS: [(i32, i32); 11] =
        [(30, 3), (29, 3), (28, 3), (27, 3), (26, 5), (28, 3), (29, 3), (28, 3), (27, 2), (26, 2), (25, 2)];
    for (row, (x, width)) in ROWS.into_iter().enumerate() {
        image.rect(left + x, top + 15 + row as i32, width, 1, YELLOW);
    }
}
