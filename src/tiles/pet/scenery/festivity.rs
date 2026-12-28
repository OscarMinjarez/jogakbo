//! What each holiday adds to where the cat lives.
use super::super::art::{draw, glitter, paint, stand};
use super::super::calendar::Holiday;
use super::super::wardrobe::Hat;
use super::stage::{draw_paper_flags, hang};
use crate::graphics::{Image, Pixel};
use crate::tiles::weather::sky::{draw_disc, round, MOON};
use std::f64::consts::PI;

const PINE: &str = "\
.........Y.........
........YYY........
.........Y.........
.........G.........
........GGG........
.......GGGGG.......
......GGGGGGG......
.....GGGGGGGGG.....
.......GGGGG.......
......GGGGGGG......
.....GGGGGGGGG.....
....GGGGGGGGGGG....
...GGGGGGGGGGGGG...
.....GGGGGGGGG.....
....GGGGGGGGGGG....
...GGGGGGGGGGGGG...
..GGGGGGGGGGGGGGG..
.GGGGGGGGGGGGGGGGG.
........NNN........
........NNN........
........NNN........";
/// Column and row of the lights of the pine.
const PINE_LIGHTS: [(i32, i32); 10] =
    [(9, 5), (7, 7), (11, 8), (8, 11), (12, 11), (5, 12), (6, 15), (10, 15), (13, 16), (3, 17)];

const GIFT: &str = "\
..Y.Y..
...Y...
RRRYRRR
RRRYRRR
YYYYYYY
RRRYRRR
RRRYRRR";

const PUMPKIN: &str = "\
.....G.....
..OOOGOOO..
.OOOOOOOOO.
OOYOOOOOYOO
OYYYOOOYYYO
OOOOOYOOOOO
OYOYOYOYOYO
.OYYYYYYYO.
..OOOOOOO..";

const BAT: [&str; 2] =
    ["K..K.K..K\nKKKKKKKKK\n.KKKKKKK.\n....K....", "...K.K...\n.KKKKKKK.\nKKKKKKKKK\nK...K...K"];

const BALLOON: &str = "\
.###.
#W###
#####
#####
.###.
..#..
..S..
.S...
..S..
...S.
..S..";

const CANDLE: &str = "..Y..\n.YOY.\n..Y..\n.WWW.\n.WWW.\n.WWW.\n.WWW.\nRRRRR";
const MARIGOLD: &str = ".OYO.\nOYOYO\n.OYO.\n..g..";
const CARNATION: &str = "P.M.P\nPMPMP\n.PMP.\n..G..\n.GG..\n..G..";
const LANTERN: &str = ".YYY.\nRRRRR\nRYRYR\nRRRRR\n.YYY.\n..Y..\n..Y..";
const KITE: &str = "...B...\n..BBB..\n.BBWBB.\nRRWWWRR\n.RRWRR.\n..RRR..\n...R...\n...S...\n..S....\n...S...";
const HEART: &str = ".RR.RR.\nRRRRRRR\nRWRRRRR\nRRRRRRR\n.RRRRR.\n..RRR..\n...R...";
/// Rice cakes of the harvest, on a plate.
const SONGPYEON: &str =
    "...WWW.PPP...\n..WWWWPPPPP..\n.GGGWWWWPPP..\nGGGGGWWWWWWW.\nNNNNNNNNNNNNN\n..NNNNNNNNN..";
/// Giyeok, nieun, mieum, ieung and hieut.
const LETTERS: [&str; 5] = [
    "#####\n....#\n....#\n....#\n....#",
    "#....\n#....\n#....\n#....\n#####",
    "#####\n#...#\n#...#\n#...#\n#####",
    ".###.\n#...#\n#...#\n#...#\n.###.",
    "..#..\n#####\n.###.\n#...#\n.###.",
];

/// Whether it already has something where the tree is.
pub fn replaces_tree(holiday: Option<Holiday>) -> bool {
    holiday == Some(Holiday::Christmas)
}

/// For when it is not wearing that of a dance.
pub fn hat(holiday: Holiday) -> Hat {
    match holiday {
        Holiday::NewYear | Holiday::Children => Hat::Party,
        Holiday::ThreeKings => Hat::Crown,
        Holiday::Seollal | Holiday::Chuseok | Holiday::Hangul => Hat::Gat,
        Holiday::Valentine | Holiday::Mothers => Hat::Bow,
        Holiday::Independence => Hat::Straw,
        Holiday::Halloween => Hat::Witch,
        Holiday::DayOfTheDead => Hat::Marigolds,
        Holiday::Christmas => Hat::Santa,
    }
}

/// In the sky, behind everything.
pub fn draw_sky(image: &mut Image, holiday: Holiday, step: i32) {
    let width = image.width as i32;
    match holiday {
        Holiday::NewYear => (0..3).for_each(|i| draw_firework(image, i, step)),
        Holiday::ThreeKings => draw_guiding_star(image, width - 14, 12, step),
        Holiday::Chuseok => draw_disc(image, width - 18, 17, 13, MOON),
        Holiday::Seollal => {
            let sway = round(3.0 * (f64::from(step) * 0.1).sin());
            draw(image, width - 20 + sway, 12, KITE);
        }
        Holiday::Halloween => {
            for i in 0..2 {
                let x = (step + i * 37) % (width + 20) - 10;
                let y = 9 + i * 9 + round(3.0 * (f64::from(step) * 0.3 + f64::from(i)).sin());
                draw(image, x, y, BAT[((step / 2 + i) % 2) as usize]);
            }
        }
        _ => {}
    }
}

/// On the ground, and what hangs.
pub fn draw_things(image: &mut Image, holiday: Holiday, ground: i32, step: i32) {
    let width = image.width as i32;
    match holiday {
        Holiday::Christmas => {
            draw_pine(image, 10, ground, step);
            stand(image, width - 6, ground + 3, GIFT);
        }
        Holiday::NewYear => draw_balloons(image, ground, step, b"YSY"),
        Holiday::ThreeKings => {
            for x in [22, width - 14, width - 5] {
                stand(image, x, ground + 2 + x % 2, GIFT);
            }
        }
        Holiday::Seollal => draw_lanterns(image, step),
        Holiday::Valentine => {
            for i in 0..5 {
                let rise = (step / 2 + i * 11) % ground;
                draw(image, (i * 23 + 3) % width, ground - 6 - rise, HEART);
            }
        }
        Holiday::Children => draw_balloons(image, ground, step, b"RYBGM"),
        Holiday::Mothers => {
            (0..width / 8).for_each(|i| stand(image, i * 8 + 4, ground + 1 + i % 2 * 3, CARNATION));
        }
        Holiday::Independence => draw_pennants(image, step, b"GWR"),
        Holiday::Hangul => draw_letters(image, step),
        Holiday::Chuseok => stand(image, width - 9, ground + 3, SONGPYEON),
        Holiday::Halloween => {
            stand(image, width - 8, ground + 3, PUMPKIN);
            draw_embers(image, width - 8, ground - 2, step);
        }
        Holiday::DayOfTheDead => {
            draw_paper_flags(image, step);
            for i in 0..width / 9 {
                stand(image, i * 9 + 3, ground + 1 + i % 2 * 3, MARIGOLD);
            }
            for x in [width - 12, width - 5] {
                stand(image, x, ground + 2, CANDLE);
            }
        }
    }
}

fn draw_pine(image: &mut Image, x: i32, ground: i32, step: i32) {
    let rows = PINE.lines().count() as i32;
    stand(image, x, ground, PINE);
    for (i, (column, row)) in PINE_LIGHTS.into_iter().enumerate() {
        if let Some(color) = glitter(i as i32, step / 4, b"RYBPC") {
            image.dot(x - 9 + column, ground - rows + 1 + row, color);
        }
    }
}

fn draw_firework(image: &mut Image, i: i32, step: i32) {
    const LIFE: i32 = 18;
    let age = (step + i * 6) % LIFE;
    let round_number = (step + i * 6) / LIFE;
    let (x, y) = ((i * 41 + round_number * 23 + 9) % image.width as i32, 8 + (i * 5 + round_number * 3) % 11);
    let Some(color) = glitter(i + round_number, 0, b"YCPGO") else { return };
    if age < 4 {
        image.rect(x, y + (4 - age) * 5, 1, 3, color);
        return;
    }
    let radius = f64::from((age - 3).min(8));
    let is_fading = age > 13;
    for ray in 0..10 {
        let angle = f64::from(ray) * PI / 5.0;
        let (across, down) = (angle.cos() * radius, angle.sin() * radius);
        if !is_fading || (ray + step) % 2 == 0 {
            image.dot(x + round(across), y + round(down), color);
            image.dot(x + round(across * 0.6), y + round(down * 0.6), color);
        }
    }
}

fn draw_guiding_star(image: &mut Image, x: i32, y: i32, step: i32) {
    let Some(color) = paint(b'Y') else { return };
    let length = 7 + step / 4 % 2;
    image.rect(x - length, y, 2 * length + 1, 1, color);
    image.rect(x, y - length, 1, 2 * length + 1, color);
    draw_disc(image, x, y, 2, color);
    for i in 1..=3 {
        [(i, i), (-i, i), (i, -i), (-i, -i)].into_iter().for_each(|(a, b)| image.dot(x + a, y + b, color));
    }
}

fn colored(image: &mut Image, x: i32, y: i32, rows: &str, color: Option<Pixel>) {
    image.letters(x, y, rows, |letter| if letter == b'#' { color } else { paint(letter) });
}

fn draw_balloons(image: &mut Image, ground: i32, step: i32, colors: &[u8]) {
    let width = image.width as i32;
    for (i, x) in [1, 7, 13, width - 13, width - 7].into_iter().enumerate() {
        let i = i as i32;
        let float = round(1.5 * (f64::from(step) * 0.2 + f64::from(i) * 1.9).sin());
        let y = ground - 27 - i * 5 % 11 + float;
        colored(image, x, y, BALLOON, paint(colors[i as usize % colors.len()]));
    }
}

fn draw_lanterns(image: &mut Image, step: i32) {
    let Some(string) = paint(b'S') else { return };
    (0..image.width as i32).for_each(|x| image.dot(x, hang(x, 0), string));
    for (i, x) in (6..image.width as i32).step_by(14).enumerate() {
        stand(image, x + (step / 5 + i as i32) % 2, hang(x, 0) + 7, LANTERN);
    }
}

/// Small triangles with the colors of a flag.
fn draw_pennants(image: &mut Image, step: i32, colors: &[u8]) {
    let Some(string) = paint(b'S') else { return };
    (0..image.width as i32).for_each(|x| image.dot(x, hang(x, 1), string));
    for (i, x) in (3..image.width as i32 + 3).step_by(8).enumerate() {
        let Some(color) = paint(colors[i % colors.len()]) else { continue };
        let sway = (step / 4 + i as i32) % 2;
        for (row, half) in [3, 3, 2, 2, 1, 1, 0].into_iter().enumerate() {
            let shift = if row > 3 { sway } else { 0 };
            image.rect(x - half + shift, hang(x, 1) + 1 + row as i32, 2 * half + 1, 1, color);
        }
    }
}

fn draw_letters(image: &mut Image, step: i32) {
    let width = image.width as i32;
    for (i, rows) in LETTERS.into_iter().enumerate() {
        let i = i as i32;
        let float = round(2.0 * (f64::from(step) * 0.15 + f64::from(i) * 1.3).sin());
        let x = 3 + i * (width - 8) / LETTERS.len() as i32;
        colored(image, x, 5 + i % 2 * 5 + float, rows, glitter(i, 0, b"YCPGO"));
    }
}

/// The light inside of the pumpkin.
fn draw_embers(image: &mut Image, x: i32, y: i32, step: i32) {
    if let Some(color) = paint(b'O').filter(|_| step % 7 < 2) {
        image.rect(x - 3, y, 1, 1, color);
        image.rect(x + 3, y, 1, 1, color);
    }
}
