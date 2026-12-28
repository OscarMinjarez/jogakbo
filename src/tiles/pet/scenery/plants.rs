//! The tree, the ground and what falls, in each season.
use super::super::art::{draw, paint};
use super::super::calendar::Season;
use crate::graphics::{mix, rgb, Image, Pixel, BLACK};
use crate::tiles::weather::sky::{draw_disc, round};

const TRUNK: Pixel = rgb(0x6b4a35);

const FLOWER: &str = ".P.\nPYP\n.P.\n.G.";
const SUNFLOWER: &str = ".YYY.\nYYNYY\n.YYY.\n..G..\n.GG..\n..G..";
const MUSHROOM: &str = ".RRR.\nRWRRR\n..W..\n..W..";
const BUTTERFLY: [&str; 2] = ["O.O\nOKO\nO.O", ".O.\n.K.\n.O."];

/// By day: at night all of them are darker.
fn leaves(season: Season) -> (Pixel, Pixel) {
    match season {
        Season::Spring => (rgb(0xf0a3c0), rgb(0xdb7fa6)),
        Season::Summer => (rgb(0x4f8a57), rgb(0x3f7547)),
        Season::Autumn => (rgb(0xd9822b), rgb(0xb85a24)),
        Season::Winter => (rgb(0x8fa3b0), rgb(0x8fa3b0)),
    }
}

/// The ground, and its edge.
pub fn ground(season: Season, is_day: bool) -> (Pixel, Pixel) {
    let (ground, edge) = match season {
        Season::Spring => (0x4a7d4a, 0x76ad68),
        Season::Summer => (0x3f6b45, 0x5b9160),
        Season::Autumn => (0x7a6233, 0xa8843f),
        Season::Winter => (0x5d6b62, 0x8b9a8c),
    };
    let shade = |color| if is_day { rgb(color) } else { mix(rgb(color), BLACK, 45) };
    (shade(ground), shade(edge))
}

pub fn draw_tree(image: &mut Image, season: Season, is_day: bool, ground: i32) {
    let shade = |color| if is_day { color } else { mix(color, BLACK, 45) };
    let (light, dark) = leaves(season);
    let (light, dark, trunk) = (shade(light), shade(dark), shade(TRUNK));
    image.rect(9, ground - 14, 3, 15, trunk);
    if season == Season::Winter {
        return draw_branches(image, ground, trunk);
    }
    draw_disc(image, 10, ground - 23, 7, light);
    draw_disc(image, 5, ground - 18, 5, light);
    draw_disc(image, 15, ground - 18, 5, light);
    for (x, up) in [(6, 25), (12, 27), (4, 17), (9, 20), (15, 21), (17, 16), (12, 16)] {
        image.rect(x, ground - up, 2, 1, dark);
    }
}

/// Without leaves.
fn draw_branches(image: &mut Image, ground: i32, trunk: Pixel) {
    image.rect(10, ground - 24, 1, 10, trunk);
    for (x, up, side) in [(9, 15, -1), (11, 17, 1), (10, 21, -1), (10, 23, 1)] {
        for i in 1..=5 {
            image.rect(x + i * side, ground - up - i, 1, 2, trunk);
        }
    }
}

pub fn draw_details(image: &mut Image, season: Season, is_day: bool, ground: i32, step: i32) {
    let width = image.width as i32;
    match season {
        Season::Spring => {
            for x in [3, 22, width - 14, width - 5] {
                draw(image, x, ground - 2 + x % 3, FLOWER);
            }
            if is_day {
                let x = width - 20 + round(9.0 * (f64::from(step) * 0.09).sin());
                let y = ground - 22 + round(5.0 * (f64::from(step) * 0.17).sin());
                draw(image, x, y, BUTTERFLY[(step / 2 % 2) as usize]);
            }
            draw_falling(image, step, ground, b'P');
        }
        Season::Summer if is_day => draw(image, width - 8, ground - 5, SUNFLOWER),
        Season::Summer => draw_fireflies(image, step, ground),
        Season::Autumn => {
            draw(image, width - 9, ground - 3, MUSHROOM);
            for i in 0..width / 9 {
                let letter = b"ORY"[i as usize % 3];
                paint(letter)
                    .into_iter()
                    .for_each(|leaf| image.rect(i * 9 + i % 4, ground + 1 + i % 3 * 2, 2, 1, leaf));
            }
            draw_falling(image, step, ground, b'O');
        }
        // it only snows if it is snowing
        Season::Winter => {}
    }
}

/// Leaves, or petals.
fn draw_falling(image: &mut Image, step: i32, ground: i32, letter: u8) {
    let Some(color) = paint(letter) else { return };
    let width = image.width as i32;
    for i in 0..width / 11 {
        let fall = (step / 2 + i * 13) % ground;
        let sway = round(3.0 * (f64::from(step) * 0.15 + f64::from(i)).sin());
        image.rect((i * 29 + sway).rem_euclid(width), fall, 2, 1, color);
    }
}

fn draw_fireflies(image: &mut Image, step: i32, ground: i32) {
    let Some(light) = paint(b'Y') else { return };
    for i in 0..image.width as i32 / 9 {
        let x = i * 17 % image.width as i32 + round(3.0 * (f64::from(step) * 0.1 + f64::from(i)).sin());
        let y = ground - 6 - i * 7 % 22 + round(2.0 * (f64::from(step) * 0.13 + f64::from(i)).cos());
        if (step / 3 + i) % 4 != 0 {
            image.dot(x, y, light);
        }
    }
}
