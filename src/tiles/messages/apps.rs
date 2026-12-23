//! The messaging apps that are known.
use crate::graphics::{rgb, Image, Pixel, CLEAR, WHITE};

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
    pub fn icon(&self) -> Image {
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
