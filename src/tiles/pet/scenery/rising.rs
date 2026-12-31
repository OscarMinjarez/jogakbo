//! What goes up around the cat while it dances.
use super::super::art::{draw, paint};
use crate::graphics::{Image, GREEN, YELLOW};
use crate::tiles::pet::face::PINK;
use crate::tiles::weather::sky::DROP;

#[derive(Clone, Copy, PartialEq)]
pub enum Rising {
    Nothing,
    Notes,
    Hearts,
    Stars,
    Petals,
    Sparks,
    Confetti,
    Bubbles,
    Tears,
    /// Of flowers of another tree.
    Marigolds,
}

const HEART: &str = ".P.P.\nPPPPP\nPPPPP\n.PPP.\n..P..";
const STAR: &str = "..Y..\n.YYY.\nYYWYY\n.YYY.\n..Y..";
const PETAL: &str = ".RR\nRRR\nRR.";
const SPARK: &str = ".O.\nOYO\n.O.";
const MARIGOLD: &str = ".O.\nOYO\n.O.";
const TEAR: &str = ".C.\n.C.\nCWC\nCCC\n.C.";
const BUBBLE: &str = ".CC.\nCW.C\nC..C\n.CC.";

/// Steps until each one is at the top.
const TRIP: i32 = 40;

impl Rising {
    /// center: the middle of the cat. top: that of the drawing.
    pub fn draw(self, image: &mut Image, center: i32, top: i32, step: i32) {
        if self == Rising::Confetti {
            return draw_confetti(image, center, top, step);
        }
        for i in 0..4 {
            let rise = (step + i * 10) % TRIP;
            let x = if i % 2 == 0 { center - 18 - rise / 4 } else { center + 14 + rise / 4 };
            let y = top + 34 - rise * 3 / 4;
            match self {
                Rising::Nothing | Rising::Confetti => {}
                Rising::Notes => draw_note(image, x, y, i),
                Rising::Hearts => draw(image, x, y, HEART),
                Rising::Stars => draw(image, x, y, STAR),
                Rising::Sparks => draw(image, x + step % 2, y, SPARK),
                Rising::Bubbles => draw(image, x + step / 4 % 2, y, BUBBLE),
                // these come down
                Rising::Tears => draw(image, x, top + 4 + rise, TEAR),
                Rising::Marigolds => draw(image, x + step / 3 % 3, top + 4 + rise, MARIGOLD),
                Rising::Petals => draw(image, x + step / 3 % 3, top + 4 + rise, PETAL),
            }
        }
    }
}

/// It falls all over the place, turning.
fn draw_confetti(image: &mut Image, center: i32, top: i32, step: i32) {
    for i in 0..18 {
        let fall = (step + i * 17) % 44;
        let x = center - 27 + i * 23 % 54 + (step / 3 + i) % 3;
        let is_flat = (step / 2 + i) % 2 == 0;
        let (width, height) = if is_flat { (2, 1) } else { (1, 2) };
        if let Some(color) = paint(b"MCYGOV"[i as usize % 6]) {
            image.rect(x, top + fall, width, height, color);
        }
    }
}

fn draw_note(image: &mut Image, x: i32, y: i32, i: i32) {
    let color = [YELLOW, GREEN, PINK, DROP][i as usize];
    image.rect(x, y + 4, 3, 2, color);
    image.rect(x + 2, y, 1, 5, color);
    image.rect(x + 3, y, 2, 2, color);
}
