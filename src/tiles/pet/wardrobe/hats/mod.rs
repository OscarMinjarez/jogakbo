//! What goes on the head, that is 12 wide.
mod drawings;

use crate::graphics::{Image, Pixel};
use crate::tiles::pet::art::{paint, stand};
use drawings::*;

#[derive(Clone, Copy, PartialEq)]
pub enum Hat {
    None,
    /// With the color of the song.
    Headphones,
    Tejana,
    Cowboy,
    Charro,
    Straw,
    Cap,
    Rasta,
    Fedora,
    Beret,
    Afro,
    LongHair,
    Fringe,
    Bow,
    Star,
    Wig,
    Santa,
    Witch,
    Party,
    Crown,
    Marigolds,
    Gat,
    Texana,
    Mohawk,
    Panama,
    Bowler,
    Bandana,
    Slick,
    Pompadour,
    RoseComb,
    Feathers,
    Turban,
    Beanie,
    Propeller,
}

impl Hat {
    #[cfg(test)]
    const ALL: [Hat; 34] = [
        Hat::None,
        Hat::Headphones,
        Hat::Tejana,
        Hat::Cowboy,
        Hat::Charro,
        Hat::Straw,
        Hat::Cap,
        Hat::Rasta,
        Hat::Fedora,
        Hat::Beret,
        Hat::Afro,
        Hat::LongHair,
        Hat::Fringe,
        Hat::Bow,
        Hat::Star,
        Hat::Wig,
        Hat::Santa,
        Hat::Witch,
        Hat::Party,
        Hat::Crown,
        Hat::Marigolds,
        Hat::Gat,
        Hat::Texana,
        Hat::Mohawk,
        Hat::Panama,
        Hat::Bowler,
        Hat::Bandana,
        Hat::Slick,
        Hat::Pompadour,
        Hat::RoseComb,
        Hat::Feathers,
        Hat::Turban,
        Hat::Beanie,
        Hat::Propeller,
    ];

    fn drawing(self) -> Option<Drawing> {
        Some(match self {
            Hat::None | Hat::Headphones => return None,
            Hat::Tejana => TEJANA,
            Hat::Cowboy => COWBOY,
            Hat::Charro => CHARRO,
            Hat::Straw => STRAW,
            Hat::Cap => CAP,
            Hat::Rasta => RASTA,
            Hat::Fedora => FEDORA,
            Hat::Beret => BERET,
            Hat::Afro => AFRO,
            Hat::LongHair => LONG_HAIR,
            Hat::Fringe => FRINGE,
            Hat::Bow => BOW,
            Hat::Star => STAR,
            Hat::Wig => WIG,
            Hat::Santa => SANTA,
            Hat::Witch => WITCH,
            Hat::Party => PARTY,
            Hat::Crown => CROWN,
            Hat::Marigolds => MARIGOLDS,
            Hat::Gat => GAT,
            Hat::Texana => TEXANA,
            Hat::Mohawk => MOHAWK,
            Hat::Panama => PANAMA,
            Hat::Bowler => BOWLER,
            Hat::Bandana => BANDANA,
            Hat::Slick => SLICK,
            Hat::Pompadour => POMPADOUR,
            Hat::RoseComb => ROSE_COMB,
            Hat::Feathers => FEATHERS,
            Hat::Turban => TURBAN,
            Hat::Beanie => BEANIE,
            Hat::Propeller => PROPELLER,
        })
    }

    /// From the corner of the head. The song is the color of the headphones.
    pub fn draw(self, image: &mut Image, (x, y): (i32, i32), song: Pixel) {
        if self == Hat::Headphones {
            draw_headphones(image, x, y, song);
        }
        if let Some((rows, last_row)) = self.drawing() {
            stand(image, x + 6, y + last_row, rows);
        }
        if self == Hat::Fringe {
            draw_headset(image, x, y);
        }
    }
}

fn draw_headphones(image: &mut Image, x: i32, y: i32, color: Pixel) {
    image.rect(x + 2, y + 1, 8, 1, color);
    image.rect(x - 2, y + 5, 3, 5, color);
    image.rect(x + 11, y + 5, 3, 5, color);
    image.rect(x - 1, y + 2, 1, 3, color);
    image.rect(x + 12, y + 2, 1, 3, color);
}

/// The microphone of who dances while singing.
fn draw_headset(image: &mut Image, x: i32, y: i32) {
    if let Some(black) = paint(b'K') {
        image.rect(x + 12, y + 6, 1, 4, black);
        image.rect(x + 9, y + 10, 4, 1, black);
        image.rect(x + 8, y + 10, 2, 2, black);
    }
}

/// All the rows of a drawing measure the same: otherwise it would be crooked.
#[test]
fn straight_rows() {
    for (rows, _) in Hat::ALL.into_iter().filter_map(Hat::drawing) {
        let width = rows.lines().next().unwrap().len();
        assert!(rows.lines().all(|row| row.len() == width), "{rows}");
    }
}
