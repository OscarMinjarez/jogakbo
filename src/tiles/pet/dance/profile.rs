//! Draws the cat from one side, to dance in profile.
use super::super::face::{Eyes, Face, FUR, LIGHT, PINK, PUPIL, SHADE, STRIPE, TONGUE};
use super::super::wardrobe::Outfit;
use super::pose::{Pose, Turn};
use super::torso;
use crate::graphics::{mix, Image, Pixel, BLACK, WHITE};
use crate::tiles::music::Mouth;

/// It is drawn looking to the right: the points are counted from the middle of the cat, forwards and down.
struct Side<'a> {
    image: &'a mut Image,
    middle: i32,
    is_left: bool,
}

impl Side<'_> {
    fn rect(&mut self, x: i32, y: i32, width: i32, height: i32, color: Pixel) {
        let x = if self.is_left { self.middle - x - width } else { self.middle + x };
        self.image.rect(x, y, width, height, color);
    }

    fn dot(&mut self, x: i32, y: i32, color: Pixel) {
        self.rect(x, y, 1, 1, color);
    }
}

/// middle: that of the cat. y: its feet, that are over the ground if it jumps. The song is a color.
pub fn draw(
    image: &mut Image,
    (middle, y, ground): (i32, i32, i32),
    pose: &Pose,
    outfit: &Outfit,
    (step, mouth): (i32, Mouth),
    song: Pixel,
) {
    let head = (pose.lean + pose.head.0, y - 24 + pose.head.1);
    let is_left = pose.turn == Turn::ProfileLeft;
    let lean = if is_left { -pose.lean } else { pose.lean };
    let mut side = Side { image, middle, is_left };
    let sleeve = outfit.clothes.sleeve().unwrap_or(FUR);
    let [near, far] = pose.paws;
    draw_tail(&mut side, y - 12, step);
    draw_legs(&mut side, y, ground, pose.feet);
    draw_arm(&mut side, (pose.lean, y - 9), far, mix(sleeve, BLACK, 25));
    torso::leaning(side.image, (y - 12, y - 2), lean, |image| {
        draw_body(&mut Side { image, middle, is_left }, y - 12, outfit);
    });
    let across = if is_left { -head.0 } else { head.0 };
    let corner = (middle - 6 + across, head.1);
    if pose.faces_us {
        let turn = if is_left { Turn::Left } else { Turn::Right };
        Face { turn, eyes: pose.eyes, mouth }.draw(side.image, corner);
    } else {
        draw_head(&mut side, head, pose.eyes, mouth);
    }
    if outfit.has_shades {
        side.rect(head.0 - 5, head.1 + 6, 6, 1, BLACK);
        side.rect(head.0 + 1, head.1 + 6, 4, 3, BLACK);
    }
    outfit.hat.draw(side.image, corner, song);
    draw_arm(&mut side, (pose.lean, y - 9), near, sleeve);
}

fn draw_tail(side: &mut Side, body: i32, step: i32) {
    let swing = [0, 1, 0, -1][step.rem_euclid(4) as usize];
    side.rect(-7, body + 4, 4, 2, SHADE);
    side.rect(-9, body, 2, 5, FUR);
    side.rect(-9 + swing, body - 3, 2, 3, STRIPE);
}

/// feet: how much the one in front is raised, and how much the one behind is kicked back.
fn draw_legs(side: &mut Side, y: i32, ground: i32, [front, behind]: [i32; 2]) {
    let top = y - 3;
    if behind > 0 {
        side.rect(-4, top, 3, 2, SHADE);
        side.rect(-8, ground - behind, 6, 2, FUR);
        side.rect(-10, ground - 1 - behind, 2, 4, LIGHT);
    } else {
        side.rect(-4, top, 3, ground - top, SHADE);
        side.rect(-4, ground - 1, 4, 1, LIGHT);
    }
    let length = (ground - front - top).max(2);
    side.rect(0, top, 3, length, FUR);
    side.rect(0, top + length - 1, 4, 1, LIGHT);
}

fn draw_body(side: &mut Side, y: i32, outfit: &Outfit) {
    side.rect(-4, y, 8, 10, FUR);
    side.rect(2, y + 2, 2, 7, LIGHT);
    let clothes = &outfit.clothes;
    if let Some(jacket) = clothes.sleeve() {
        side.rect(-4, y, 8, 9, jacket);
        side.rect(-4, y, 1, 9, mix(jacket, BLACK, 25));
    }
    if let Some(skirt) = clothes.skirt_color() {
        side.rect(-5, y + 7, 10, 2, skirt);
        side.rect(-6, y + 9, 12, 1, mix(skirt, BLACK, 25));
    }
}

/// With only one eye and the nose at the front.
fn draw_head(side: &mut Side, (x, y): (i32, i32), eyes: Eyes, mouth: Mouth) {
    side.rect(x + 1, y + 1, 3, 2, SHADE);
    side.rect(x - 4, y, 2, 1, FUR);
    side.rect(x - 4, y + 1, 4, 2, FUR);
    side.rect(x - 3, y + 1, 1, 2, PINK);
    side.rect(x - 5, y + 3, 10, 9, FUR);
    side.rect(x - 4, y + 12, 8, 1, SHADE);
    [5, 7, 9].into_iter().for_each(|row| side.rect(x - 5, y + row, 2, 1, STRIPE));
    side.rect(x + 3, y + 8, 4, 4, LIGHT);
    side.rect(x + 6, y + 8, 1, 1, PINK);
    side.rect(x, y + 9, 2, 1, mix(FUR, PINK, 60));
    match eyes {
        Eyes::Open => {
            side.rect(x + 2, y + 5, 2, 3, PUPIL);
            side.dot(x + 3, y + 5, WHITE);
        }
        Eyes::Closed => side.rect(x + 1, y + 7, 3, 1, PUPIL),
        Eyes::Happy | Eyes::Wink => {
            side.dot(x + 1, y + 7, PUPIL);
            side.dot(x + 2, y + 6, PUPIL);
            side.dot(x + 3, y + 7, PUPIL);
        }
    }
    match mouth {
        Mouth::Closed => side.rect(x + 5, y + 10, 2, 1, STRIPE),
        Mouth::Small => side.rect(x + 5, y + 10, 2, 1, TONGUE),
        Mouth::Wide => side.rect(x + 4, y + 10, 3, 2, TONGUE),
    }
}

/// From the shoulder, that is in the middle of the body.
fn draw_arm(side: &mut Side, (x, y): (i32, i32), (away, down): (i32, i32), color: Pixel) {
    let length = away.abs().max(down.abs()).max(1);
    for i in 0..=length {
        side.rect(x + away * i / length - 1, y + down * i / length - 1, 3, 3, color);
    }
    side.rect(x + away - 1, y + down - 1, 3, 3, LIGHT);
    side.rect(x + away - 1, y + down + 1, 3, 1, STRIPE);
}
