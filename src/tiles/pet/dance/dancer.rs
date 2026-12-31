//! Draws the cat in the middle of a dance, seen from the front.
use super::super::face::{Face, FUR, LIGHT, SHADE, STRIPE};
use super::super::scenery::tint;
use super::super::wardrobe::{draw_shades, Outfit};
use super::pose::{Paw, Pose, Turn, HIP, MOUTH};
use super::profile;
use super::torso;
use crate::graphics::{Image, Pixel, BLACK};
use crate::tiles::music::{Mouth, Voice};

/// Where the elbow is with a paw at the hip, from the shoulder.
const ELBOW: Paw = (4, 2);

/// x is its side and ground its feet when it is still. The song is a color.
pub fn draw(
    image: &mut Image,
    (x, ground): (i32, i32),
    pose: &Pose,
    outfit: &Outfit,
    (step, voice): (i32, Voice),
    song: Pixel,
) {
    let (x, y) = (x + pose.across, ground - pose.height);
    if pose.is_profile() {
        draw_shadow(image, x + 6, ground, pose.height);
        let mouth = mouth(pose, outfit, step, voice);
        return profile::draw(image, (x + 6, y, ground), pose, outfit, (step, mouth), song);
    }
    let body = (x + 1, y - 12);
    let is_from_behind = pose.turn == Turn::Back;
    draw_shadow(image, x + 6, ground, pose.height);
    if !is_from_behind {
        draw_tail(image, x + 11, y, pose, step);
    }
    draw_legs(image, x, y, ground, pose);
    torso::leaning(image, (body.1, y - 2), pose.lean, |image| {
        draw_body(image, body, pose.turn);
        outfit.clothes.draw(image, body, step, is_from_behind);
    });
    if is_from_behind {
        draw_tail(image, x + 5, y, pose, step);
    }

    let x = x + pose.lean;
    let head = (x + pose.head.0, y - 24 + pose.head.1);
    let shoulders = [(x, y - 10), (x + 11, y - 10)];
    let hands = [reach(shoulders[0], pose.paws[0], -1), reach(shoulders[1], pose.paws[1], 1)];
    let sleeve = outfit.clothes.sleeve().unwrap_or(FUR);
    let draw_paws = |image: &mut Image| {
        for (i, side) in [-1, 1].into_iter().enumerate() {
            let mut start = shoulders[i];
            if pose.paws[i] == HIP {
                start = reach(shoulders[i], ELBOW, side);
                draw_arm(image, shoulders[i], start, sleeve);
            }
            draw_paw(image, start, hands[i], sleeve);
        }
    };
    // from behind, they are in front of the cat
    if is_from_behind {
        draw_paws(image);
    }
    let mouth = mouth(pose, outfit, step, voice);
    Face { turn: pose.turn, eyes: pose.eyes, mouth }.draw(image, head);
    if outfit.has_shades && !is_from_behind {
        draw_shades(image, head);
    }
    outfit.hat.draw(image, head, song);
    if !is_from_behind {
        draw_paws(image);
        outfit.held.draw(image, body, hands, step);
    }
}

/// It sings what the singer does, also without a microphone. If it is not known when that is, it sings all
/// the time that it has one in front.
fn mouth(pose: &Pose, outfit: &Outfit, step: i32, voice: Voice) -> Mouth {
    match voice {
        Voice::Singing(mouth) | Voice::Holding(mouth) => mouth,
        Voice::Quiet => Mouth::Closed,
        Voice::Unknown => {
            let is_singing = outfit.held.is_microphone() && pose.paws[1] == MOUTH && step % 4 != 3;
            if is_singing {
                Mouth::Small
            } else {
                Mouth::Closed
            }
        }
    }
}

fn reach((x, y): (i32, i32), (away, down): Paw, side: i32) -> (i32, i32) {
    (x + away * side, y + down)
}

/// Smaller the higher it jumps.
fn draw_shadow(image: &mut Image, center: i32, ground: i32, height: i32) {
    let half = 8 - height.clamp(0, 5);
    for (row, half) in [(-1, half), (0, half - 1)] {
        (center - half..center + half).for_each(|x| tint(image, x, ground + row, BLACK, 35));
    }
}

/// It swings, and its tip arrives later than the rest.
fn draw_tail(image: &mut Image, x: i32, y: i32, pose: &Pose, step: i32) {
    const SWING: [i32; 6] = [0, 1, 1, 0, -1, -1];
    let swing = |step: i32| SWING[step.rem_euclid(6) as usize];
    // when it jumps, the tail is left behind
    let y = y + pose.height.clamp(-1, 3);
    image.rect(x, y - 5, 3, 2, SHADE);
    image.rect(x + 2, y - 7, 2, 3, FUR);
    image.rect(x + 3 + swing(step), y - 10, 2, 4, FUR);
    image.rect(x + 3 + swing(step - 1), y - 12, 2, 2, STRIPE);
}

/// They bend or stretch to where the feet are.
fn draw_legs(image: &mut Image, x: i32, y: i32, ground: i32, pose: &Pose) {
    for (i, left) in [x + 2, x + 7].into_iter().enumerate() {
        let top = y - 3;
        let length = (ground - pose.feet[i] - top).max(2);
        let outwards = if i == 0 { -pose.spread[i] } else { pose.spread[i] };
        for row in 0..length {
            let color = if row == length - 1 { LIGHT } else { FUR };
            image.rect(left + outwards * row / (length - 1), top + row, 3, 1, color);
        }
    }
}

fn draw_body(image: &mut Image, (x, y): (i32, i32), turn: Turn) {
    image.rect(x, y, 10, 10, FUR);
    image.rect(x + 9, y, 1, 10, SHADE);
    match turn {
        Turn::Front => image.rect(x + 3, y + 2, 4, 7, LIGHT),
        Turn::Left | Turn::ProfileLeft => image.rect(x, y + 2, 3, 7, LIGHT),
        Turn::Right | Turn::ProfileRight => image.rect(x + 7, y + 2, 3, 7, LIGHT),
        Turn::Back => [2, 5, 8].into_iter().for_each(|row| image.rect(x + 3, y + row, 4, 1, STRIPE)),
    }
}

fn draw_arm(image: &mut Image, start: (i32, i32), end: (i32, i32), color: Pixel) {
    let (across, down) = (end.0 - start.0, end.1 - start.1);
    let length = across.abs().max(down.abs()).max(1);
    for i in 0..=length {
        let (x, y) = (start.0 + across * i / length, start.1 + down * i / length);
        image.rect(x - 1, y - 1, 3, 3, color);
    }
}

/// The arm and its hand.
fn draw_paw(image: &mut Image, start: (i32, i32), hand: (i32, i32), color: Pixel) {
    draw_arm(image, start, hand, color);
    image.rect(hand.0 - 1, hand.1 - 1, 3, 3, LIGHT);
    image.rect(hand.0 - 1, hand.1 + 1, 3, 1, STRIPE);
}
