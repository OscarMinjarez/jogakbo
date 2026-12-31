//! What is behind the cat when it dances somewhere that is not its usual place.
use super::super::art::{glitter, paint, stand};
use super::stage::Spot;
use super::tint;
use crate::graphics::{mix, rgb, Image, Pixel, BLACK, WHITE};
use crate::tiles::weather::sky::{draw_disc, round};

const PALM: &str = "\
....ggG..GGg....
..gGGGGGGGGGGg..
.gGG.gGGGGg.GGg.
gG..GGGNNGGG..Gg
g..GG..NN..GG..g
..Gg...NN...gG..
..g....tN....g..
.......NN.......
.......NN.......
......Nt........
......NN........
......NN........
.....tN.........
.....NN.........
.....NN.........
....Nt..........
....NN..........
....NN..........
...NNNN.........";

/// Buildings with somebody awake.
pub fn draw_city(image: &mut Image, spot: Spot, step: i32) {
    const WIDTH: i32 = 9;
    let (near, far) = (rgb(0x1b2036), rgb(0x272e4a));
    for i in 0..=image.width as i32 / WIDTH {
        let x = i * WIDTH;
        let height = 14 + i * 7 % 13;
        image.rect(x - 4, spot.ground - height - 7, WIDTH - 1, height + 7, far);
        image.rect(x, spot.ground - height, WIDTH, height, near);
        for (row, y) in (spot.ground - height + 2..spot.ground - 2).step_by(4).enumerate() {
            for column in 0..2 {
                // each one is turned on and off from time to time
                let is_lit = (i * 5 + row as i32 * 3 + column * 2 + step / 40) % 3 == 0;
                let light = if is_lit { rgb(0xf6cf45) } else { rgb(0x10131f) };
                image.rect(x + 2 + column * 3, y, 2, 2, light);
            }
        }
    }
    image.rect(0, spot.ground, image.width as i32, image.height as i32, rgb(0x2c2f3a));
    image.rect(0, spot.ground, image.width as i32, 1, rgb(0x4a4e5e));
}

/// The wall of an alley, with something painted.
pub fn draw_bricks(image: &mut Image, spot: Spot) {
    const HEIGHT: i32 = 4;
    let (brick, joint) = (rgb(0x5a2f2c), rgb(0x3a2022));
    let width = image.width as i32;
    image.rect(0, 0, width, spot.ground, brick);
    for (row, y) in (0..spot.ground).step_by(HEIGHT as usize).enumerate() {
        image.rect(0, y, width, 1, joint);
        let start = if row % 2 == 0 { 0 } else { 4 };
        (start..width).step_by(8).for_each(|x| image.rect(x, y, 1, HEIGHT, joint));
    }
    draw_graffiti(image, spot);
    image.rect(0, spot.ground, width, image.height as i32, rgb(0x33343c));
    image.rect(0, spot.ground, width, 1, rgb(0x54565f));
}

fn draw_graffiti(image: &mut Image, spot: Spot) {
    const BOLT: &str = "...YYY\n..YYY.\n.YYY..\nYYYYYY\n..YYY.\n.YYY..\nYY....\nY.....";
    const RING: &str = ".MMMM.\nM...MM\nM..M.M\nM.M..M\nMM...M\n.MMMM.";
    stand(image, spot.center - 20, spot.ground - 22, BOLT);
    stand(image, spot.center + 21, spot.ground - 24, RING);
}

pub fn draw_beach(image: &mut Image, spot: Spot, is_day: bool, step: i32) {
    let light = |color| if is_day { rgb(color) } else { mix(rgb(color), BLACK, 50) };
    let width = image.width as i32;
    let sea = spot.ground - 9;
    image.rect(0, sea, width, 9, light(0x2f8fb8));
    image.rect(0, sea, width, 1, light(0x7fd0e6));
    for i in 0..width / 7 {
        let x = (i * 19 + step / 2) % width;
        image.rect(x, sea + 2 + i * 5 % 6, 3, 1, light(0xb9e6f2));
    }
    image.rect(0, spot.ground, width, image.height as i32, light(0xe0c184));
    let foam = round(f64::from(step) * 0.2).rem_euclid(2);
    image.rect(0, spot.ground - 1 + foam, width, 1, light(0xf4f4ee));
    stand(image, spot.center - 21, spot.ground + 3, PALM);
}

/// At the sides and at the top, with boards on the floor.
pub fn draw_curtains(image: &mut Image, spot: Spot, color: u8) {
    const OPEN: i32 = 19;
    let Some(cloth) = paint(color) else { return };
    let width = image.width as i32;
    image.rect(0, 0, width, spot.ground, rgb(0x1a1420));
    let fold = |x: i32| match x.rem_euclid(5) {
        0 => mix(cloth, BLACK, 60),
        1 | 4 => mix(cloth, BLACK, 40),
        _ => mix(cloth, BLACK, 20),
    };
    for x in (0..width).filter(|x| (x - spot.center).abs() >= OPEN) {
        image.rect(x, 0, 1, spot.ground, fold(x));
    }
    for x in 0..width {
        let drop = 6 - ((x - spot.center).rem_euclid(12) - 6).abs() / 2;
        image.rect(x, 0, 1, drop, fold(x));
        image.dot(x, drop, rgb(0xd9a93a));
    }
    image.rect(0, spot.ground, width, image.height as i32, rgb(0x7a4f2e));
    for row in [0, 3, 6] {
        image.rect(0, spot.ground + row, width, 1, rgb(0x99683f));
    }
}

/// The domes of a palace, with lamps.
pub fn draw_palace(image: &mut Image, spot: Spot, step: i32) {
    let (wall, edge, lit) = (rgb(0x5b2a63), rgb(0x8a4590), rgb(0xf6b545));
    let base = spot.ground - 16;
    for (x, radius) in [(spot.center - 20, 6), (spot.center + 20, 6), (spot.center, 10)] {
        draw_disc(image, x, base - radius / 2, radius, edge);
        draw_disc(image, x, base - radius / 2 + 1, radius - 1, wall);
        image.rect(x, base - radius / 2 - radius - 4, 1, 5, lit);
    }
    let width = image.width as i32;
    image.rect(0, base, width, 16, wall);
    image.rect(0, base, width, 1, edge);
    for x in (spot.center % 11..width).step_by(11) {
        image.rect(x - 2, base + 6, 5, 10, rgb(0x2c1433));
        image.rect(x - 1, base + 5, 3, 1, rgb(0x2c1433));
        if let Some(light) = glitter(x, step / 4, b"YOY") {
            image.rect(x, base + 2, 1, 2, light);
        }
    }
    image.rect(0, spot.ground, width, image.height as i32, rgb(0x8c3b4a));
    image.rect(0, spot.ground, width, 1, lit);
}

/// Behind the cat, from one side to the other.
pub fn draw_rainbow(image: &mut Image, spot: Spot) {
    const COLORS: [Pixel; 6] =
        [rgb(0xe8534a), rgb(0xf0954a), rgb(0xf6cf45), rgb(0x55b567), rgb(0x4f8fe0), rgb(0x9a6be0)];
    const RADIUS: i32 = 38;
    for y in 0..spot.ground {
        for x in 0..image.width as i32 {
            let (across, up) = (x - spot.center, spot.ground + 4 - y);
            let distance = f64::from(across * across + up * up).sqrt();
            let band = (RADIUS - round(distance)).div_euclid(2);
            if let Some(color) = usize::try_from(band).ok().and_then(|band| COLORS.get(band)) {
                tint(image, x, y, *color, 70);
            }
        }
    }
    for x in [spot.center - 24, spot.center + 24] {
        draw_disc(image, x, spot.ground - 3, 4, WHITE);
        draw_disc(image, x + 5, spot.ground - 1, 3, WHITE);
        draw_disc(image, x - 5, spot.ground - 1, 3, WHITE);
    }
}
