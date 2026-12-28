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

impl Held {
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

fn draw_microphone(image: &mut Image, (x, y): (i32, i32)) {
    if let (Some(handle), Some(head)) = (paint(b'K'), paint(b'S')) {
        image.rect(x, y - 2, 1, 4, handle);
        image.rect(x - 1, y - 4, 3, 3, head);
    }
}
