//! The drawings of the mascot: 56x54 fat pixels.
use super::super::hearts::draw_hearts;
use super::snowman::SNOWMAN;
use crate::graphics::{
    rgb, Image, Pixel, ART_HEIGHT, ART_WIDTH, BACKGROUND, BLACK, BORDER, GRAY, GREEN, GROUND, ORANGE, RED,
    TEXT, WHITE, YELLOW,
};

const FLOOR: i32 = 49;
const SHADE: Pixel = rgb(0xbf694d);
const EYE: Pixel = BLACK;
const ICE: Pixel = rgb(0xc2d9ef);
const BLUE: Pixel = rgb(0x6a9bcc);

#[derive(Clone, Copy, PartialEq)]
enum Eyes {
    Open,
    Closed,
    Happy,
    Cross,
}

#[derive(Clone, Copy)]
struct Pose {
    /// Height of the jump.
    jump: i32,
    /// Where it looks: -1, 0 or 1.
    look: i32,
    eyes: Eyes,
    /// Height of each arm.
    left_arm: i32,
    right_arm: i32,
}

const STILL: Pose = Pose { jump: 0, look: 0, eyes: Eyes::Open, left_arm: 0, right_arm: 0 };

pub fn scene(state: &str, step: i32) -> Image {
    let mut image = empty_room(ART_WIDTH, ART_HEIGHT);
    let blink = if step % 23 == 0 { Eyes::Closed } else { Eyes::Open };
    match state {
        "ready" => {
            draw_claude(&mut image, 26, Pose { look: -1, eyes: blink, ..STILL });
            draw_snowman(&mut image);
        }
        "asleep" => {
            draw_claude(&mut image, 26, Pose { look: -1, eyes: Eyes::Closed, ..STILL });
            draw_snores(&mut image, step);
            draw_snowman(&mut image);
        }
        "thinking" | "compacting" => {
            draw_claude(&mut image, 12, Pose { look: step / 8 % 3 - 1, eyes: blink, ..STILL });
            draw_thought(&mut image, step);
        }
        "waiting" => {
            let (left_arm, right_arm) = if step % 2 == 1 { (5, 2) } else { (2, 5) };
            let jump = [0, 2, 4, 2][step as usize % 4];
            draw_claude(&mut image, 16, Pose { jump, left_arm, right_arm, ..STILL });
            draw_exclamation(&mut image);
        }
        "done" => {
            let jump = [0, 3, 4, 2, 0, 0][step as usize % 6];
            draw_claude(&mut image, 16, Pose { jump, eyes: Eyes::Happy, left_arm: 6, right_arm: 6, ..STILL });
            draw_check(&mut image);
        }
        "error" => {
            draw_claude(&mut image, 16, Pose { eyes: Eyes::Cross, left_arm: -3, right_arm: -3, ..STILL });
            draw_cross(&mut image);
        }
        _ => {
            let fast = matches!(state, "writing" | "running" | "working");
            let hand = if fast { step % 2 } else { step / 4 % 2 };
            let (left_arm, right_arm) = ((1 - hand) * 2, hand * 2);
            draw_claude(&mut image, 7, Pose { look: 1, eyes: blink, left_arm, right_arm, ..STILL });
            draw_monitor(&mut image, state, step);
        }
    }
    image
}

/// It was touched: jumps with its arms up.
pub fn happy_scene(poked: i32) -> Image {
    let mut image = empty_room(ART_WIDTH, ART_HEIGHT);
    let jump = [0, 4, 7, 8, 7, 4, 0][poked as usize % 7];
    let wave = poked % 2 * 3;
    let pose = Pose { jump, look: 0, eyes: Eyes::Happy, left_arm: 4 + wave, right_arm: 7 - wave };
    draw_claude(&mut image, 16, pose);
    draw_hearts(&mut image, 27, 16, poked);
    image
}

fn empty_room(width: usize, height: usize) -> Image {
    let mut image = Image::new(width, height, BACKGROUND);
    let floor = height as i32 - (ART_HEIGHT as i32 - FLOOR);
    image.rect(0, floor, width as i32, height as i32, GROUND);
    image.rect(0, floor, width as i32, 1, BORDER);
    image
}

/// The scene in the middle of a room of this size.
pub fn on_wide_floor(scene: &Image, width: usize, height: usize) -> Image {
    let mut image = empty_room(width, height);
    image.paste(scene, (width - scene.width) / 2, height - scene.height);
    image
}

/// x is the left edge of the body, which is 24x18.
fn draw_claude(image: &mut Image, x: i32, pose: Pose) {
    let top = FLOOR - 24 - pose.jump;
    let right_arm_top = top + 7 - pose.right_arm;
    image.rect(x - 6, top + 7 - pose.left_arm, 6, 6, ORANGE);
    image.rect(x + 24, right_arm_top, 6, 6, ORANGE);
    image.rect(x, top, 24, 18, ORANGE);
    image.rect(x + 21, top, 3, 18, SHADE);
    image.rect(x + 27, right_arm_top, 3, 6, SHADE);
    for leg in [0, 6, 15] {
        image.rect(x + leg, top + 18, 3, 6, ORANGE);
    }
    image.rect(x + 21, top + 18, 3, 6, SHADE);
    for eye in [4, 17] {
        draw_eye(image, x + eye + pose.look * 3, top + 5, pose.eyes);
    }
}

fn draw_eye(image: &mut Image, x: i32, y: i32, eyes: Eyes) {
    match eyes {
        Eyes::Open => image.rect(x, y, 3, 3, EYE),
        Eyes::Closed => image.rect(x, y + 2, 3, 1, EYE),
        Eyes::Happy => {
            image.rect(x, y + 1, 1, 2, EYE);
            image.dot(x + 1, y, EYE);
            image.rect(x + 2, y + 1, 1, 2, EYE);
        }
        Eyes::Cross => {
            for i in 0..3 {
                image.dot(x + i, y + i, EYE);
                image.dot(x + 2 - i, y + i, EYE);
            }
        }
    }
}

fn draw_snowman(image: &mut Image) {
    let height = SNOWMAN.lines().count() as i32;
    image.letters(2, FLOOR - height, SNOWMAN, |letter| match letter {
        b'W' => Some(WHITE),
        b'B' => Some(ICE),
        b'D' => Some(GRAY),
        _ => None,
    });
}

/// Two letters Z that go up.
fn draw_snores(image: &mut Image, step: i32) {
    for i in 0..2 {
        let rise = (step / 2 + i * 5) % 10;
        let (x, y) = (44 + rise / 3, 21 - rise - i);
        image.rect(x, y, 4, 1, GRAY);
        image.dot(x + 2, y + 1, GRAY);
        image.dot(x + 1, y + 2, GRAY);
        image.rect(x, y + 3, 4, 1, GRAY);
    }
}

/// A bubble with three dots.
fn draw_thought(image: &mut Image, step: i32) {
    image.rect(31, 7, 21, 11, BORDER);
    image.rect(32, 6, 19, 13, BORDER);
    image.rect(33, 20, 3, 2, BORDER);
    for dot in 0..3 {
        let (rise, color) = if step % 4 == dot { (1, ORANGE) } else { (0, GRAY) };
        image.rect(35 + dot * 5, 11 - rise, 3, 3, color);
    }
}

fn draw_exclamation(image: &mut Image) {
    image.rect(26, 3, 4, 10, YELLOW);
    image.rect(26, 15, 4, 3, YELLOW);
}

fn draw_check(image: &mut Image) {
    for i in 0..3 {
        image.rect(21 + i * 2, 10 + i * 2, 3, 2, GREEN);
    }
    for i in 0..5 {
        image.rect(27 + i * 2, 12 - i * 2, 3, 2, GREEN);
    }
}

fn draw_cross(image: &mut Image) {
    for i in 0..8 {
        image.rect(24 + i, 7 + i, 2, 1, RED);
        image.rect(31 - i, 7 + i, 2, 1, RED);
    }
}

/// The computer, with something different on its screen for each kind of work.
fn draw_monitor(image: &mut Image, state: &str, step: i32) {
    let (x, y) = (38, 27);
    image.rect(x, y, 18, 16, BORDER);
    image.rect(x + 1, y + 1, 16, 14, BLACK);
    image.rect(x + 7, y + 16, 4, 4, BORDER);
    image.rect(x + 4, y + 20, 10, 2, BORDER);
    match state {
        "writing" => draw_code(image, x, y, step),
        "reading" => draw_page(image, x, y, step),
        "running" => draw_prompt(image, x, y, step),
        "web" => draw_globe(image, x, y, step),
        "agents" => draw_helpers(image, x, y, step),
        _ => {
            for dot in 0..3 {
                let color = if step % 3 == dot { ORANGE } else { GRAY };
                image.rect(x + 4 + dot * 4, y + 7, 2, 2, color);
            }
        }
    }
}

/// Colored lines that are being typed.
fn draw_code(image: &mut Image, x: i32, y: i32, step: i32) {
    let typed = step % 28 * 2;
    for (row, width, color) in [(0, 9, BLUE), (1, 12, ORANGE), (2, 7, GREEN), (3, 11, TEXT)] {
        let visible = width.min(typed - row * 12).max(0);
        image.rect(x + 2 + row % 2 * 2, y + 3 + row * 3, visible, 1, color);
    }
}

/// Lines of text, with the one being read lit.
fn draw_page(image: &mut Image, x: i32, y: i32, step: i32) {
    for (row, width) in [(0, 12), (1, 10), (2, 12), (3, 7)] {
        let color = if step / 3 % 4 == row { TEXT } else { GRAY };
        image.rect(x + 3, y + 3 + row * 3, width, 1, color);
    }
}

/// A terminal with its cursor.
fn draw_prompt(image: &mut Image, x: i32, y: i32, step: i32) {
    for i in 0..3 {
        image.dot(x + 3 + i, y + 4 + i, GREEN);
        image.dot(x + 3 + i, y + 8 - i, GREEN);
    }
    if step % 4 < 2 {
        image.rect(x + 8, y + 8, 4, 1, GREEN);
    }
    image.rect(x + 3, y + 11, 1 + step % 12, 1, GRAY);
}

fn draw_globe(image: &mut Image, x: i32, y: i32, step: i32) {
    for (row, width) in [4, 8, 10, 10, 10, 10, 8, 4].into_iter().enumerate() {
        image.rect(x + 9 - width / 2, y + 4 + row as i32, width, 1, BLUE);
    }
    image.rect(x + 4, y + 7, 10, 1, WHITE);
    image.rect(x + 5 + step % 8, y + 5, 1, 6, WHITE);
}

/// Two small mascots.
fn draw_helpers(image: &mut Image, x: i32, y: i32, step: i32) {
    for i in 0..2 {
        let x = x + i * 7;
        let y = y - (step / 2 + i) % 2;
        image.rect(x + 3, y + 6, 5, 4, ORANGE);
        image.rect(x + 3, y + 10, 1, 2, ORANGE);
        image.rect(x + 7, y + 10, 1, 2, ORANGE);
        image.dot(x + 4, y + 7, EYE);
        image.dot(x + 6, y + 7, EYE);
    }
}
