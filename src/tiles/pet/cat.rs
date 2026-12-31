//! The drawings of the cat. In all of them, y is the ground.
use super::face::{Eyes, Face, Head, FUR, LIGHT, SHADE, STRIPE};
use crate::graphics::{Image, Pixel, ORANGE, RED, TEXT};

fn draw_head(image: &mut Image, head: Head, eyes: Eyes) -> Head {
    Face::front(eyes).draw(image, head);
    head
}

pub struct Walk {
    pub facing_right: bool,
    /// 0 or 1; None when still.
    pub step: Option<i32>,
    /// 0 or 1.
    pub tail: i32,
    pub eyes: Eyes,
}

/// Side view, 27 wide.
pub fn draw_walker(image: &mut Image, x: i32, y: i32, pose: Walk) -> Head {
    const WIDTH: i32 = 27;
    let mut rect = |left: i32, top: i32, width: i32, height: i32, color: Pixel| {
        let left = if pose.facing_right { x + left } else { x + WIDTH - left - width };
        image.rect(left, y + top, width, height, color);
    };
    // tail
    rect(3, -11, 3, 2, FUR);
    rect(1 + pose.tail, -17, 2, 4, FUR);
    rect(2, -14, 2, 4, FUR);
    rect(1 + pose.tail, -18, 2, 1, STRIPE);
    // legs
    for (leg, left) in [(0, 5), (1, 8), (2, 15), (3, 18)] {
        let lift = pose.step.map_or(0, |step| (leg + step) % 2);
        let color = if leg % 2 == 0 { STRIPE } else { FUR };
        rect(left + lift, -5, 2, 5 - lift, color);
    }
    // body
    rect(4, -12, 17, 8, FUR);
    rect(3, -11, 1, 6, FUR);
    rect(4, -5, 17, 1, SHADE);
    for stripe in [7, 10, 13] {
        rect(stripe, -12, 1, 4, STRIPE);
    }
    let head = if pose.facing_right { x + 15 } else { x };
    draw_head(image, (head, y - 21 + pose.step.unwrap_or(0)), pose.eyes)
}

/// Sitting with its eyes closed, moving its head and its tail.
pub fn draw_petted(image: &mut Image, x: i32, y: i32, poked: i32) -> Head {
    let sway = [0, 1, 1, 0, -1, -1][poked as usize % 6];
    let tail = poked / 2 % 2;
    image.rect(x + 11, y - 2, 6, 2, FUR);
    image.rect(x + 16, y - 6 - tail, 2, 5 + tail, FUR);
    image.rect(x + 16 + tail, y - 7 - tail, 2, 1, STRIPE);
    image.rect(x, y - 9, 12, 9, FUR);
    image.rect(x + 1, y - 12, 10, 3, FUR);
    image.rect(x + 4, y - 10, 4, 7, LIGHT);
    for paw in [x + 2, x + 7] {
        image.rect(paw, y - 2, 3, 2, LIGHT);
    }
    draw_head(image, (x + sway, y - 23), Eyes::Happy)
}

pub fn draw_sleeper(image: &mut Image, x: i32, y: i32, step: i32) {
    let breath = if step / 8 % 2 == 0 { 1 } else { 0 };
    image.rect(x + 2, y - 9 - breath, 16, 2 + breath, FUR);
    image.rect(x, y - 7, 22, 6, FUR);
    image.rect(x + 1, y - 1, 24, 1, STRIPE);
    for stripe in [5, 8, 11] {
        image.rect(x + stripe, y - 9 - breath, 1, 4, STRIPE);
    }
    draw_head(image, (x + 14, y - 13), Eyes::Closed);
    image.rect(x - 1, y - 3, 14, 3, STRIPE);
    for i in 0..3 {
        let rise = (step / 2 + i * 6) % 18;
        draw_letter_z(image, x + 28 + rise / 2, y - 14 - rise);
    }
}

fn draw_letter_z(image: &mut Image, x: i32, y: i32) {
    image.rect(x, y, 4, 1, TEXT);
    image.dot(x + 2, y + 1, TEXT);
    image.dot(x + 1, y + 2, TEXT);
    image.rect(x, y + 3, 4, 1, TEXT);
}

/// x is the handle, y the top and height that of the handle.
pub fn draw_umbrella(image: &mut Image, x: i32, y: i32, height: i32) {
    image.rect(x, y, 1, height, TEXT);
    image.rect(x, y - 2, 1, 2, TEXT);
    for (row, half) in [(0, 5), (1, 8), (2, 10), (3, 12), (4, 13), (5, 14)] {
        image.rect(x - half, y + row, half * 2 + 1, 1, RED);
        image.rect(x - half / 3, y + row, half / 3 * 2 + 1, 1, ORANGE);
    }
    for i in 0..4 {
        image.rect(x - 14 + i * 8, y + 6, 5, 1, RED);
    }
}
