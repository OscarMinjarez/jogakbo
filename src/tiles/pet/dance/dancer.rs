//! Draws the cat in the middle of a dance, seen from the front.
use super::super::cat::{draw_turned_head, FUR, STRIPE};
use super::super::wardrobe::{draw_shades, Outfit};
use super::pose::{Paw, Pose, Turn};
use crate::graphics::{Image, Pixel, WHITE};

/// x is its side and ground its feet when it is still. The song is a color.
pub fn draw(
    image: &mut Image,
    (x, ground): (i32, i32),
    pose: &Pose,
    outfit: &Outfit,
    step: i32,
    song: Pixel,
) {
    let (x, y) = (x + pose.across, ground - pose.height);
    let body = (x + 1, y - 12);
    let is_from_behind = pose.turn == Turn::Back;
    if !is_from_behind {
        draw_tail(image, x + 11, y, pose);
    }
    draw_legs(image, x, y, ground, pose.feet);
    draw_body(image, body, pose.turn);
    outfit.clothes.draw(image, body, step, is_from_behind);
    if is_from_behind {
        draw_tail(image, x + 5, y, pose);
    }

    let head = (x + pose.head.0, y - 24 + pose.head.1);
    let shoulders = [(x, y - 10), (x + 11, y - 10)];
    let hands = [reach(shoulders[0], pose.paws[0], -1), reach(shoulders[1], pose.paws[1], 1)];
    let sleeve = outfit.clothes.sleeve().unwrap_or(FUR);
    let draw_paws = |image: &mut Image| {
        for (shoulder, hand) in shoulders.into_iter().zip(hands) {
            draw_paw(image, shoulder, hand, sleeve);
        }
    };
    // from behind, they are in front of the cat
    if is_from_behind {
        draw_paws(image);
    }
    draw_turned_head(image, head, pose.turn, pose.has_eyes_open);
    if outfit.has_shades && !is_from_behind {
        draw_shades(image, head);
    }
    outfit.hat.draw(image, head, song);
    if !is_from_behind {
        draw_paws(image);
        outfit.held.draw(image, body, hands, step);
    }
}

fn reach((x, y): (i32, i32), (away, down): Paw, side: i32) -> (i32, i32) {
    (x + away * side, y + down)
}

fn draw_tail(image: &mut Image, x: i32, y: i32, pose: &Pose) {
    image.rect(x, y - 6, 4, 2, FUR);
    image.rect(x + 3, y - 10 + pose.height, 2, 5, FUR);
}

/// They bend or stretch to where the feet are.
fn draw_legs(image: &mut Image, x: i32, y: i32, ground: i32, feet: [i32; 2]) {
    for (left, raised) in [x + 2, x + 7].into_iter().zip(feet) {
        let top = y - 3;
        image.rect(left, top, 3, (ground - raised - top).max(2), FUR);
    }
}

fn draw_body(image: &mut Image, (x, y): (i32, i32), turn: Turn) {
    image.rect(x, y, 10, 10, FUR);
    match turn {
        Turn::Front => image.rect(x + 3, y + 2, 4, 7, WHITE),
        Turn::Left => image.rect(x, y + 2, 3, 7, WHITE),
        Turn::Right => image.rect(x + 7, y + 2, 3, 7, WHITE),
        Turn::Back => [2, 5, 8].into_iter().for_each(|row| image.rect(x + 3, y + row, 4, 1, STRIPE)),
    }
}

/// From the shoulder to the hand.
fn draw_paw(image: &mut Image, shoulder: (i32, i32), hand: (i32, i32), color: Pixel) {
    let (across, down) = (hand.0 - shoulder.0, hand.1 - shoulder.1);
    let length = across.abs().max(down.abs()).max(1);
    for i in 0..=length {
        let (x, y) = (shoulder.0 + across * i / length, shoulder.1 + down * i / length);
        image.rect(x - 1, y - 1, 3, 3, color);
    }
    image.rect(hand.0 - 1, hand.1 - 1, 3, 3, FUR);
    image.rect(hand.0 - 1, hand.1 + 1, 3, 1, STRIPE);
}
