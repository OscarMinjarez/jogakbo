//! What goes on the body, that is 10 wide and 10 high.
use super::super::art::{glitter, paint};
use crate::graphics::{mix, Image, Pixel, BLACK};

/// What is seen where the jacket opens.
#[derive(Clone, Copy, PartialEq)]
pub enum Front {
    Fur,
    Shirt,
    /// A shirt with a bow tie of this color.
    Bow(u8),
    /// Closed, with a chain.
    Chain(u8),
    /// Closed.
    Plain,
}

/// The colors are letters of the drawings.
#[derive(Clone, Copy)]
pub struct Clothes {
    pub jacket: Option<u8>,
    /// The edges of the jacket.
    pub trim: Option<u8>,
    pub front: Front,
    pub skirt: Option<u8>,
    /// The edge of a skirt that reaches the feet.
    pub ruffles: Option<u8>,
    pub belt: Option<u8>,
    pub is_shiny: bool,
}

impl Clothes {
    pub const NONE: Clothes = Clothes {
        jacket: None,
        trim: None,
        front: Front::Fur,
        skirt: None,
        ruffles: None,
        belt: None,
        is_shiny: false,
    };

    pub const fn jacket(color: u8, front: Front) -> Clothes {
        Clothes { jacket: Some(color), front, ..Clothes::NONE }
    }

    pub const fn trim(self, color: u8) -> Clothes {
        Clothes { trim: Some(color), ..self }
    }

    pub const fn skirt(self, color: u8) -> Clothes {
        Clothes { skirt: Some(color), ..self }
    }

    pub const fn ruffles(self, color: u8) -> Clothes {
        Clothes { ruffles: Some(color), ..self }
    }

    pub const fn belt(self, color: u8) -> Clothes {
        Clothes { belt: Some(color), ..self }
    }

    pub const fn shiny(self) -> Clothes {
        Clothes { is_shiny: true, ..self }
    }

    pub fn sleeve(&self) -> Option<Pixel> {
        self.jacket.and_then(paint)
    }

    pub fn skirt_color(&self) -> Option<Pixel> {
        self.skirt.and_then(paint)
    }

    /// From the corner of the body.
    pub fn draw(&self, image: &mut Image, (x, y): (i32, i32), step: i32, is_from_behind: bool) {
        if let Some(jacket) = self.sleeve() {
            image.rect(x, y, 10, 9, jacket);
            image.rect(x + 9, y, 1, 9, shade(jacket));
            if !is_from_behind {
                self.draw_front(image, x, y);
            }
        }
        if self.is_shiny {
            self.draw_sequins(image, x, y, step);
        }
        if let Some(belt) = self.belt.and_then(paint) {
            image.rect(x, y + 8, 10, 1, belt);
            paint_all(image, b'Y', &[(x + 4, y + 8, 2, 1)]);
        }
        if let Some(skirt) = self.skirt_color() {
            image.rect(x - 1, y + 7, 12, 2, skirt);
            image.rect(x - 2, y + 9, 14, 1, shade(skirt));
            self.draw_ruffles(image, x, y, skirt);
        }
    }

    fn draw_ruffles(&self, image: &mut Image, x: i32, y: i32, skirt: Pixel) {
        let Some(edge) = self.ruffles.and_then(paint) else { return };
        image.rect(x - 2, y + 9, 14, 1, edge);
        image.rect(x - 3, y + 10, 16, 1, skirt);
        (0..8).for_each(|i| image.dot(x - 3 + 2 * i, y + 11, edge));
    }

    fn draw_front(&self, image: &mut Image, x: i32, y: i32) {
        match self.front {
            Front::Fur | Front::Shirt | Front::Bow(_) => {
                paint_all(image, b'W', &[(x + 3, y, 4, 8)]);
            }
            Front::Chain(color) => {
                paint_all(image, color, &[(x + 3, y + 1, 1, 2), (x + 6, y + 1, 1, 2), (x + 4, y + 3, 2, 2)]);
            }
            Front::Plain => {}
        }
        if let Some(trim) = self.trim {
            paint_all(image, trim, &[(x + 2, y, 1, 9), (x + 7, y, 1, 9)]);
        }
        if let Front::Bow(color) = self.front {
            paint_all(image, color, &[(x + 2, y, 2, 3), (x + 4, y + 1, 2, 1), (x + 6, y, 2, 3)]);
        }
    }

    fn draw_sequins(&self, image: &mut Image, x: i32, y: i32, step: i32) {
        for i in 0..16 {
            let (column, row) = (i * 3 % 10, i * 5 % 9);
            let is_on_jacket = self.front == Front::Plain || !(3..7).contains(&column);
            if let Some(color) = glitter(i, step, b"WYSW").filter(|_| is_on_jacket) {
                image.dot(x + column, y + row, color);
            }
        }
    }
}

/// Where there is less light.
fn shade(color: Pixel) -> Pixel {
    mix(color, BLACK, 25)
}

fn paint_all(image: &mut Image, letter: u8, places: &[(i32, i32, i32, i32)]) {
    let Some(color) = paint(letter) else { return };
    places.iter().for_each(|&(x, y, width, height)| image.rect(x, y, width, height, color));
}
