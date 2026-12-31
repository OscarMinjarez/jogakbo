//! Where the cat dances: outside, or in a concert.
use super::super::art::{glitter, paint, stand};
use super::{backdrop, tint};
use crate::graphics::{Image, BLACK};
use crate::tiles::weather::sky::{draw_disc, round};

/// The colors are letters of the drawings.
#[derive(Clone, Copy, PartialEq)]
pub enum Stage {
    Outdoors,
    /// Two spotlights that move.
    Lights(u8, u8),
    Spotlight,
    Lasers,
    DiscoBall,
    Speakers,
    Fire,
    Bulbs,
    PaperFlags,
    City,
    Alley,
    /// By day or by night.
    Beach,
    /// A theater with curtains of this color.
    Theater(u8),
    Palace,
    Rainbow,
}

/// The middle of the cat, and its ground.
#[derive(Clone, Copy)]
pub struct Spot {
    pub center: i32,
    pub ground: i32,
}

const FLAMES: [&str; 2] = [
    "\
...O....
..OO..O.
.OOO.OO.
.OYOOOO.
OOYYOYOO
OYYWYYYO",
    "\
....O...
.O..OO..
.OO.OOO.
.OOOOYO.
OOYOYYOO
OYYYWYYO",
];

const FLAG: [&str; 3] = [
    "MMMMMMM\nMM.M.MM\nM.MMM.M\nMMM.MMM\nM.MMM.M\n.M.M.M.",
    "GGGGGGG\nGG.G.GG\nG.GGG.G\nGGG.GGG\nG.GGG.G\n.G.G.G.",
    "OOOOOOO\nOO.O.OO\nO.OOO.O\nOOO.OOO\nO.OOO.O\n.O.O.O.",
];

impl Stage {
    /// The concerts are at night.
    pub fn is_at_night(self) -> bool {
        !matches!(self, Stage::Outdoors | Stage::PaperFlags | Stage::Beach | Stage::Rainbow)
    }

    /// Those that have their own instead of a tree.
    pub fn hides_garden(self) -> bool {
        matches!(self, Stage::City | Stage::Alley | Stage::Beach | Stage::Theater(_) | Stage::Palace)
    }

    pub fn draw(self, image: &mut Image, spot: Spot, is_day: bool, step: i32) {
        let Spot { center, ground } = spot;
        match self {
            Stage::Outdoors => {}
            Stage::Lights(first, second) => {
                darken(image, 35);
                let sway = round(10.0 * (f64::from(step) * 0.25).sin());
                draw_beam(image, center - 24, center - 4 + sway, ground, first);
                draw_beam(image, center + 24, center + 4 - sway, ground, second);
                draw_floor(image, ground, step, &[first, b'D', second, b'D']);
            }
            Stage::Spotlight => {
                darken(image, 45);
                draw_beam(image, center, center, ground, b'W');
            }
            Stage::Lasers => {
                darken(image, 60);
                for (i, color) in b"CMGY".iter().enumerate() {
                    let angle = f64::from(step) * 0.35 + i as f64 * 1.6;
                    draw_laser(image, center, center + round(34.0 * angle.sin()), ground, *color);
                }
                draw_floor(image, ground, step, b"CDMDGDYD");
            }
            Stage::DiscoBall => {
                darken(image, 35);
                draw_spots(image, ground, step);
                draw_ball(image, center - 17, step);
                draw_floor(image, ground, step / 2, b"MCYV");
            }
            Stage::Speakers => {
                darken(image, 15);
                draw_speaker(image, center - 27, ground, step);
                draw_speaker(image, center + 15, ground, step);
            }
            Stage::Fire => {
                darken(image, 45);
                for x in [center - 22, center + 22] {
                    stand(image, x, ground, FLAMES[step as usize % 2]);
                }
            }
            Stage::Bulbs => {
                darken(image, 10);
                draw_bulbs(image, step);
            }
            Stage::PaperFlags => draw_paper_flags(image, step),
            Stage::City => backdrop::draw_city(image, spot, step),
            Stage::Alley => backdrop::draw_bricks(image, spot),
            Stage::Beach => backdrop::draw_beach(image, spot, is_day, step),
            Stage::Theater(color) => {
                backdrop::draw_curtains(image, spot, color);
                draw_beam(image, center, center, ground, b'W');
            }
            Stage::Palace => backdrop::draw_palace(image, spot, step),
            Stage::Rainbow => backdrop::draw_rainbow(image, spot),
        }
    }
}

fn darken(image: &mut Image, percent: u32) {
    for y in 0..image.height as i32 {
        (0..image.width as i32).for_each(|x| tint(image, x, y, BLACK, percent));
    }
}

/// From the top to the ground, wider and wider.
fn draw_beam(image: &mut Image, from: i32, to: i32, ground: i32, color: u8) {
    let Some(color) = paint(color) else { return };
    for y in 0..ground {
        let middle = from + (to - from) * y / ground;
        let half = 2 + 13 * y / ground;
        (middle - half..=middle + half).for_each(|x| tint(image, x, y, color, 30));
    }
    for (row, half) in [(0, 15), (1, 14), (2, 11)] {
        (to - half..=to + half).for_each(|x| tint(image, x, ground + row, color, 45));
    }
}

fn draw_laser(image: &mut Image, from: i32, to: i32, ground: i32, color: u8) {
    let Some(color) = paint(color) else { return };
    for y in 0..ground {
        tint(image, from + (to - from) * y / ground, y, color, 90);
        tint(image, from + (to - from) * y / ground + 1, y, color, 40);
    }
}

/// Squares that light up.
fn draw_floor(image: &mut Image, ground: i32, step: i32, colors: &[u8]) {
    const SIDE: i32 = 7;
    for (i, x) in (0..image.width as i32).step_by(SIDE as usize).enumerate() {
        for (row, y) in (ground + 1..image.height as i32).step_by(3).enumerate() {
            if let Some(color) = glitter(i as i32 + row as i32, step / 2, colors) {
                image.rect(x, y, SIDE - 1, 2, color);
            }
        }
    }
}

fn draw_spots(image: &mut Image, ground: i32, step: i32) {
    for i in 0..image.width as i32 / 5 {
        let x = (i * 23 + step) % image.width as i32;
        if let Some(color) = glitter(i, step / 3, b"MCYWV") {
            image.rect(x, (i * 13 + 5) % ground, 2, 2, color);
        }
    }
}

fn draw_ball(image: &mut Image, x: i32, step: i32) {
    let Some(silver) = paint(b'S') else { return };
    image.rect(x, 0, 1, 4, silver);
    draw_disc(image, x, 9, 6, silver);
    for (i, (across, down)) in
        [(-3, -3), (1, -4), (-4, 0), (0, 0), (3, -1), (-2, 3), (2, 3)].into_iter().enumerate()
    {
        if let Some(color) = glitter(i as i32, step, b"WCWMSD") {
            image.rect(x + across, 9 + down, 2, 2, color);
        }
    }
}

fn draw_speaker(image: &mut Image, x: i32, ground: i32, step: i32) {
    let beat = i32::from(step % 4 < 2);
    let (Some(black), Some(gray), Some(silver)) = (paint(b'K'), paint(b'D'), paint(b'S')) else { return };
    image.rect(x, ground - 24, 13, 26, black);
    image.frame(x, ground - 24, 13, 26, 1, gray);
    draw_disc(image, x + 6, ground - 18, 2, gray);
    draw_disc(image, x + 6, ground - 7, 4 + beat, gray);
    draw_disc(image, x + 6, ground - 7, 2 + beat, silver);
}

/// A string of lights, as in the parties of a town.
fn draw_bulbs(image: &mut Image, step: i32) {
    let Some(wire) = paint(b'D') else { return };
    for x in 0..image.width as i32 {
        let y = hang(x, 3);
        image.dot(x, y, wire);
        if x % 6 == 3 {
            let color = glitter(x / 6, step / 3, b"YORYGYC").unwrap_or(wire);
            image.rect(x - 1, y + 1, 2, 3, color);
        }
    }
}

pub(super) fn draw_paper_flags(image: &mut Image, step: i32) {
    let Some(string) = paint(b'W') else { return };
    (0..image.width as i32).for_each(|x| image.dot(x, hang(x, 1), string));
    for (i, x) in (4..image.width as i32 + 4).step_by(9).enumerate() {
        let sway = (step / 4 + i as i32) % 2;
        stand(image, x + sway, hang(x, 1) + 6, FLAG[i % FLAG.len()]);
    }
}

/// The height of a string that hangs from one side to the other.
pub(super) fn hang(x: i32, top: i32) -> i32 {
    const LENGTH: i32 = 56;
    let from_middle = (x % LENGTH - LENGTH / 2).abs();
    top + 4 - from_middle * from_middle * 4 / (LENGTH * LENGTH / 4)
}
