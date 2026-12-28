//! What goes on the head, that is 12 wide.
use super::super::art::{paint, stand};
use crate::graphics::{Image, Pixel};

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
}

/// Its rows, and in which row of the head the last one is.
type Drawing = (&'static str, i32);

const TEJANA: Drawing = (
    "\
.....WWW..WWW.....
....WWWWWWWWWW....
....WWWWWWWWWW....
....KKKYYKKKKK....
W..WWWWWWWWWWWW..W
WWWWWWWWWWWWWWWWWW
.SSSSSSSSSSSSSSSS.",
    3,
);

const COWBOY: Drawing = (
    "\
.....TTT..TTT.....
....TTTTTTTTTT....
....TTTTTTTTTT....
....NNNNNNNNNN....
T..TTTTTTTTTTTT..T
TTTTTTTTTTTTTTTTTT
.tttttttttttttttt.",
    3,
);

const CHARRO: Drawing = (
    "\
..........KKKKKK..........
.........KKKKKKKK.........
.........KYKKKKYK.........
Y........KKYKKYKK........Y
KY.......YYYYYYYY.......YK
KKYYKKKKKKKKKKKKKKKKKKYYKK
.KKKKYKKYKKYKKYKKYKKYKKKK.
..KKKKKKKKKKKKKKKKKKKKKK..",
    3,
);

const STRAW: Drawing = (
    "\
.....TTTTTT.....
....TTTTTTTT....
....RRRRRRRR....
.TTTTTTTTTTTTTT.
TTTTTTTTTTTTTTTT
.tttttttttttttt.",
    3,
);

const CAP: Drawing = (
    "\
...RRRRRRRR.....
..RRRRRRRRRR....
..RRRWWWRRRR....
..RRRRRRRRRR....
..KKKKKKKKKKRRRR
............RRRR",
    4,
);

const RASTA: Drawing = (
    "\
....RRRRRR....
..RRRRRRRRRR..
.YYYYYYYYYYYY.
.YYYYYYYYYYYY.
.GGGGGGGGGGGG.
.KKKKKKKKKKKK.
NN..........NN
N............N
NN..........NN
N............N
NN..........NN",
    8,
);

const FEDORA: Drawing = (
    "\
....DDD.DDD.....
...DDDDDDDDDD...
...DDDDDDDDDD...
...RRRRRRRRRR...
DDDDDDDDDDDDDDDD
.KKKKKKKKKKKKKK.",
    3,
);

const BERET: Drawing = (
    "\
......M.......
...MMMMMMMM...
.MMMMMMMMMMMM.
MMMMMMMMMMMMMM
.MMMMMMMMMMMM.",
    3,
);

const AFRO: Drawing = (
    "\
.....NNNNNNNN.....
...NNNNNNNNNNNN...
..NNNNNNNNNNNNNN..
.NNNNNNNNNNNNNNNN.
.NNNNNNNNNNNNNNNN.
NNNNNNNNNNNNNNNNNN
NNNNNNNNNNNNNNNNNN
NNNN..........NNNN
NNN............NNN
NNN............NNN
.NN............NN.",
    7,
);

const LONG_HAIR: Drawing = (
    "\
....NNNNNNNN....
..NNNNNNNNNNNN..
.NNNNNNNNNNNNNN.
NNNNNNNNNNNNNNNN
NNNN...NN...NNNN
NNN..........NNN
NNN..........NNN
NNN..........NNN
NNN..........NNN
NNN..........NNN
NNN..........NNN
NNN..........NNN
.NN..........NN.",
    11,
);

const FRINGE: Drawing = (
    "\
....VVVVVV....
..VVVVVVVVVV..
.VVVVVVVVVVVV.
.VVVVVVVVVVVV.
.VVVVVVVVVVVV.
.VVV.VVVV.VVV.
.VV...VV...VV.",
    5,
);

const BOW: Drawing = (
    "\
PPP....PPP
PPPP..PPPP
PPPPMMPPPP
PPPPMMPPPP
PPPP..PPPP
PPP....PPP",
    3,
);

const STAR: Drawing = (
    "\
......Y..
.....YYY.
...YYYYYY
....YYYYY
....YY.YY",
    3,
);

const WIG: Drawing = (
    "\
.....WWWWWWWW.....
...WWWWWWWWWWWW...
..WWWSWWWWWWSWWW..
.WWWWWWSWWSWWWWWW.
WWWW..........WWWW
WSW............WSW
WWW............WWW
WSW............WSW
WWW............WWW",
    8,
);

const SANTA: Drawing = (
    "\
......RRRR......
....RRRRRRRR....
...RRRRRRRRRRR..
..RRRRRRRRRRRRWW
..RRRRRRRRRR..WW
.WWWWWWWWWWWWW..
.WWWWWWWWWWWWW..",
    3,
);

const WITCH: Drawing = (
    "\
........KKK.......
.......KKKK.......
.......KKKKK......
......KKKKKK......
.....KKKKKKKK.....
.....OOOYYOOO.....
KKKKKKKKKKKKKKKKKK
.KKKKKKKKKKKKKKKK.",
    3,
);

const PARTY: Drawing = (
    "\
....YY....
....YY....
....PP....
...PCCP...
...PPPP...
..YPPPYP..
..PPCPPP..
.PPPPPCPP.",
    2,
);

const CROWN: Drawing = (
    "\
Y...Y...Y
YY.YYY.YY
YYYYYYYYY
YRYYBYYRY
YYYYYYYYY",
    2,
);

const MARIGOLDS: Drawing = (
    "\
..OO..MM..OO..
.OYYOMYYMOYYO.
OOYYOMYYMOYYOO
.OOOOOMMOOOOO.
..g..g..g..g..",
    4,
);

const GAT: Drawing = (
    "\
......KKKKKKKK......
......KKKKKKKK......
......KKKKKKKK......
......DDDDDDDD......
KKKKKKKKKKKKKKKKKKKK
.DDDDDDDDDDDDDDDDDD.",
    3,
);

impl Hat {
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
    for (rows, _) in [
        TEJANA, COWBOY, CHARRO, STRAW, CAP, RASTA, FEDORA, BERET, AFRO, LONG_HAIR, FRINGE, BOW, STAR, WIG,
        SANTA, WITCH, PARTY, CROWN, MARIGOLDS, GAT,
    ] {
        let width = rows.lines().next().unwrap().len();
        assert!(rows.lines().all(|row| row.len() == width), "{rows}");
    }
}
