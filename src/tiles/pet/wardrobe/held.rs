//! What the cat has in its paws while it dances.
use super::super::art::{draw, glitter, paint, stand};
use crate::graphics::Image;

#[derive(Clone, Copy, PartialEq)]
pub enum Held {
    Nothing,
    ElectricGuitar,
    Guitar,
    Microphone,
    Baton,
    Maracas,
    /// The light of the fans of K-pop, of this color.
    LightStick(u8),
    /// As wide as the paws are apart.
    Accordion,
    Harmonica,
    Trumpet,
    Tambourine,
    Fan,
    Rose,
    Mug,
    Balloon,
}

const ELECTRIC_GUITAR: &str = "\
.................KK
...............NNKK
.............NN....
...........NN......
.R...R...NN........
.RR.RR.NN..........
.RRRRSNR...........
..RRRRRR...........
.RRRSRRRR..........
.RRRRRRRR..........
..RRRRRR...........";

const GUITAR: &str = "\
.................NN
...............NNNN
.............NN....
...........NN......
...TTT...NN........
..TTTTTNN..........
.TTTTKKTT..........
.TTTTKKTT..........
.TTNTTTT...........
.TTTTTTT...........
..TTTTT............";

const MARACA: &str = "\
.RR.
RRYR
RYRR
.RR.
.N..
.N..";

const TRUMPET: &str = "\
.........Y
YYYYYYYYYY
..Y.Y.YYYY
..YYYYt..Y";

const TAMBOURINE: &str = "\
.YYY.
SWWWY
YWWWS
YWWWY
.SYY.";

const FAN: &str = "\
...RRR...
.RRYRYRR.
RRYRRRYRR
RYRRRRRYR
.KRRRRRK.
..KRRRK..
...KRK...
....K....";

const ROSE: &str = "\
.RR.
RRMR
RMRR
.gg.
..g.
.gg.
..g.";

const MUG: [&str; 2] = [
    "\
.W....
..W...
......
WWWWW.
WRRWWW
WRRW.W
WWWWW.",
    "\
..W...
.W....
......
WWWWW.
WRRWWW
WRRW.W
WWWWW.",
];

const BALLOON: &str = "\
..RRR..
.RRRRR.
RRWRRRR
RRRRRRR
RRRRRRR
.RRRRR.
..RRR..
...R...";

impl Held {
    pub fn is_microphone(self) -> bool {
        self == Held::Microphone
    }

    /// It needs the mouth, which cannot sing meanwhile.
    pub fn is_blown(self) -> bool {
        matches!(self, Held::Trumpet | Held::Harmonica)
    }

    /// From the corner of the body and the ends of the paws.
    pub fn draw(self, image: &mut Image, (x, y): (i32, i32), hands: [(i32, i32); 2], step: i32) {
        let right = hands[1];
        match self {
            Held::Nothing => {}
            Held::ElectricGuitar => draw(image, x - 3, y - 2, ELECTRIC_GUITAR),
            Held::Guitar => draw(image, x - 3, y - 2, GUITAR),
            Held::Microphone => draw_microphone(image, right),
            Held::Baton => {
                for (i, color) in std::iter::repeat_n(paint(b'W'), 7).flatten().enumerate() {
                    image.dot(right.0 + 1 + i as i32 / 2, right.1 - 1 - i as i32, color);
                }
            }
            Held::Maracas => hands.iter().for_each(|hand| stand(image, hand.0 + 1, hand.1, MARACA)),
            Held::Accordion => draw_accordion(image, hands),
            Held::Harmonica => draw_harmonica(image, hands),
            Held::Trumpet => draw(image, right.0 - 1, right.1 - 3, TRUMPET),
            Held::Tambourine => stand(image, right.0 + 1, right.1 - 1, TAMBOURINE),
            Held::Fan => stand(image, right.0, right.1 - 1, FAN),
            Held::Rose => stand(image, right.0, right.1, ROSE),
            Held::Mug => draw(image, right.0 - 2, right.1 - 5, MUG[step as usize / 3 % 2]),
            Held::Balloon => draw_balloon(image, right, x + 20),
            Held::LightStick(color) => {
                let light = glitter(0, step / 2, &[color, b'W', color]);
                if let (Some(light), Some(handle)) = (light, paint(b'W')) {
                    image.rect(right.0, right.1 - 4, 1, 4, handle);
                    image.rect(right.0 - 1, right.1 - 8, 3, 4, light);
                }
            }
        }
    }
}

/// It always floats beside the cat, wherever the paw is.
fn draw_balloon(image: &mut Image, (x, y): (i32, i32), side: i32) {
    const STRING: i32 = 9;
    let Some(white) = paint(b'W') else { return };
    for i in 0..=STRING {
        image.dot(x + (side - x) * i / STRING, y - i, white);
    }
    stand(image, side, y - STRING, BALLOON);
}

/// Its folds are between the paws.
fn draw_accordion(image: &mut Image, [left, right]: [(i32, i32); 2]) {
    let (Some(red), Some(white), Some(black)) = (paint(b'R'), paint(b'W'), paint(b'K')) else { return };
    let top = left.1.min(right.1) - 4;
    for x in left.0..right.0 {
        let fold = if x % 2 == 0 { white } else { black };
        image.rect(x, top + 1, 1, 6, fold);
    }
    for x in [left.0 - 1, right.0 - 1] {
        image.rect(x, top, 3, 8, red);
    }
    (0..3).for_each(|i| image.dot(right.0, top + 1 + 2 * i, white));
}

fn draw_harmonica(image: &mut Image, [left, right]: [(i32, i32); 2]) {
    let (Some(gold), Some(black)) = (paint(b'Y'), paint(b'K')) else { return };
    image.rect(left.0 + 1, left.1 - 2, right.0 - left.0 - 1, 3, gold);
    (left.0 + 2..right.0).step_by(2).for_each(|x| image.dot(x, left.1 - 1, black));
}

fn draw_microphone(image: &mut Image, (x, y): (i32, i32)) {
    if let (Some(handle), Some(head)) = (paint(b'K'), paint(b'S')) {
        image.rect(x, y - 2, 1, 4, handle);
        image.rect(x - 1, y - 4, 3, 3, head);
    }
}
