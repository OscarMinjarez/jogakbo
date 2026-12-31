//! The head of the cat, that is 12x13, and what its face says.
use super::dance::Turn;
use crate::graphics::{mix, rgb, Image, Pixel, WHITE};
use crate::tiles::music::Mouth;

pub const PINK: Pixel = rgb(0xe89aa5);
pub const FUR: Pixel = rgb(0xc4c8d4);
pub const STRIPE: Pixel = rgb(0x8389a0);
/// The fur where there is less light.
pub const SHADE: Pixel = rgb(0xa5aabd);
/// The fur of the mouth, the belly and the feet.
pub const LIGHT: Pixel = rgb(0xeef0f4);
pub const PUPIL: Pixel = rgb(0x20242c);
pub const TONGUE: Pixel = rgb(0x9c3544);

/// Corner of the head, to dress it.
pub type Head = (i32, i32);

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Eyes {
    Open,
    /// Asleep, or feeling the music.
    Closed,
    /// Closed by a smile.
    Happy,
    /// Only one of them.
    Wink,
}

pub struct Face {
    pub turn: Turn,
    pub eyes: Eyes,
    pub mouth: Mouth,
}

impl Face {
    /// Looking at whoever looks at it.
    pub fn front(eyes: Eyes) -> Face {
        Face { turn: Turn::Front, eyes, mouth: Mouth::Closed }
    }

    pub fn draw(&self, image: &mut Image, (x, y): Head) {
        draw_ears(image, x, y);
        image.rect(x, y + 3, 12, 9, FUR);
        image.rect(x + 1, y + 12, 10, 1, SHADE);
        image.rect(x + 11, y + 9, 1, 3, SHADE);
        for stripe in [x + 4, x + 7] {
            image.rect(stripe, y + 3, 1, 2, STRIPE);
        }
        let side = match self.turn {
            Turn::Front => 0,
            Turn::Left | Turn::ProfileLeft => -3,
            Turn::Right | Turn::ProfileRight => 3,
            Turn::Back => {
                [5, 7, 9].into_iter().for_each(|row| image.rect(x + 4, y + row, 4, 1, STRIPE));
                return;
            }
        };
        image.rect(x + 1, y + 1, 1, 2, PINK);
        image.rect(x + 10, y + 1, 1, 2, PINK);
        self.draw_cheeks(image, x, y);
        self.draw_eyes(image, x + side, y, x);
        self.draw_mouth(image, x + side, y);
    }

    fn draw_cheeks(&self, image: &mut Image, x: i32, y: i32) {
        let blush = mix(FUR, PINK, 60);
        if self.turn != Turn::Left {
            image.rect(x + 9, y + 9, 2, 1, blush);
            image.dot(x + 11, y + 7, STRIPE);
        }
        if self.turn != Turn::Right {
            image.rect(x + 1, y + 9, 2, 1, blush);
            image.dot(x, y + 7, STRIPE);
        }
    }

    /// x: that of the face. The eye that would be out of the head is not seen.
    fn draw_eyes(&self, image: &mut Image, x: i32, y: i32, head: i32) {
        for (eye, is_left) in [(x + 2, true), (x + 8, false)] {
            if !(head..head + 11).contains(&eye) {
                continue;
            }
            match self.eyes {
                Eyes::Open => draw_open_eye(image, eye, y),
                Eyes::Wink if is_left => draw_open_eye(image, eye, y),
                Eyes::Closed => image.rect(eye, y + 8, 2, 1, PUPIL),
                Eyes::Happy | Eyes::Wink => {
                    let left = if is_left { eye - 1 } else { eye };
                    image.dot(left, y + 8, PUPIL);
                    image.dot(left + 1, y + 7, PUPIL);
                    image.dot(left + 2, y + 8, PUPIL);
                }
            }
        }
    }

    fn draw_mouth(&self, image: &mut Image, x: i32, y: i32) {
        image.rect(x + 4, y + 9, 4, 3, LIGHT);
        image.rect(x + 5, y + 9, 2, 1, PINK);
        match self.mouth {
            Mouth::Wide => {
                image.rect(x + 4, y + 10, 4, 2, TONGUE);
                image.rect(x + 5, y + 10, 2, 1, PUPIL);
            }
            Mouth::Small => image.rect(x + 5, y + 10, 2, 2, TONGUE),
            Mouth::Closed => {
                image.dot(x + 4, y + 10, STRIPE);
                image.dot(x + 7, y + 10, STRIPE);
                image.rect(x + 5, y + 11, 2, 1, STRIPE);
            }
        }
    }
}

fn draw_ears(image: &mut Image, x: i32, y: i32) {
    image.rect(x, y, 2, 1, FUR);
    image.rect(x, y + 1, 3, 2, FUR);
    image.rect(x + 10, y, 2, 1, FUR);
    image.rect(x + 9, y + 1, 3, 2, FUR);
}

fn draw_open_eye(image: &mut Image, x: i32, y: i32) {
    image.rect(x, y + 6, 2, 3, PUPIL);
    image.dot(x, y + 6, WHITE);
}
