//! The messaging apps that are known.
use crate::graphics::{blend, icon, rgb, Image, Pixel, CLEAR, WHITE};

pub const ICON_SIZE: usize = 16;

pub struct App {
    /// Name in the data.
    pub key: &'static str,
    pub name: &'static str,
    pub color: Pixel,
    /// Background while a message is announced.
    pub alert: Pixel,
    /// 16x16. C: color of the app, W: white.
    icon: &'static str,
}

impl App {
    /// As big as the drawing at this scale.
    pub fn icon(&self, scale: usize) -> Image {
        self.smooth_icon(ICON_SIZE * scale).unwrap_or_else(|| self.drawing().upscale(scale))
    }

    fn smooth_icon(&self, side: usize) -> Option<Image> {
        let mut image = Image::new(side, side, CLEAR);
        let (whole, inside) = (side as i32, side * 3 / 4);
        let place = (side - inside) / 2;
        if self.key == "discord" {
            image.rounded(0, 0, whole, whole, whole / 4, self.color);
            image.paste(&icon(self.key, inside, WHITE)?, place, place);
        } else {
            // the phone is a hole
            let (left, size) = (whole / 8, whole * 3 / 4);
            image.rounded(left, left, size, size, size / 2, WHITE);
            let margin = side / 11;
            let logo = icon(self.key, side + 2 * margin, self.color)?;
            for y in 0..side {
                for x in 0..side {
                    let pixel = logo.row(y + margin)[x + margin];
                    let below = &mut image.pixels[y * side + x];
                    *below =
                        if *below == CLEAR { pixel } else { blend(*below, pixel | 0xff << 24, pixel >> 24) };
                }
            }
        }
        Some(image)
    }

    fn drawing(&self) -> Image {
        let mut image = Image::new(ICON_SIZE, ICON_SIZE, CLEAR);
        image.letters(0, 0, self.icon, |letter| match letter {
            b'C' => Some(self.color),
            b'W' => Some(WHITE),
            _ => None,
        });
        image
    }
}

pub const APPS: [App; 2] = [
    App {
        key: "whatsapp",
        name: "WhatsApp",
        color: rgb(0x25d366),
        alert: rgb(0x0f3b24),
        icon: "\
.....CCCCCC.....
...CCCCCCCCCC...
..CCCCCCCCCCCC..
.CCCWWCCCCCCCCC.
.CCWWWCCCCCCCCC.
CCCWWWWCCCCCCCCC
CCCWWWCCCCCCCCCC
CCCCWWCCCCCCCCCC
CCCCWWWCCCWCCCCC
CCCCCWWWCWWWCCCC
.CCCCCWWWWWWWCC.
.CCCCCCWWWWWCCC.
.CCCCCCCCCCCCC..
.CCCCCCCCCCCC...
CCCC.CCCCCC.....
CC..............",
    },
    App {
        key: "discord",
        name: "Discord",
        color: rgb(0x7983f5),
        alert: rgb(0x23274f),
        icon: "\
.CCCCCCCCCCCCCC.
CCCCCCCCCCCCCCCC
CCCCCCCCCCCCCCCC
CCCCWWCCCCWWCCCC
CCCWWWWWWWWWWCCC
CCWWWWWWWWWWWWCC
CCWWWWWWWWWWWWCC
CCWWCCWWWWCCWWCC
CWWWCCWWWWCCWWWC
CWWWCCWWWWCCWWWC
CWWWWWWWWWWWWWWC
CWWWCWWWWWWCWWWC
CCWWWCCCCCCWWWCC
CCCCCCCCCCCCCCCC
CCCCCCCCCCCCCCCC
.CCCCCCCCCCCCCC.",
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icons_are_square() {
        for app in APPS {
            assert_eq!(app.icon.lines().count(), ICON_SIZE, "{}", app.name);
            assert!(app.icon.lines().all(|row| row.len() == ICON_SIZE), "{}", app.name);
        }
    }
}
