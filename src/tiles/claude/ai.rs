//! Whose activity it is: each AI has the same mascot in its own color.
use crate::graphics::{rgb, Image, Pixel, ORANGE};

pub const CLAUDE: &str = "claude";
/// The color of the side of the mascot that is in the shade, as it is drawn.
pub const SHADE: Pixel = rgb(0xbf694d);

/// Name in the data, name to show, and colors: in the light and in the shade.
const KNOWN: [(&str, &str, Pixel, Pixel); 7] = [
    (CLAUDE, "Claude", ORANGE, SHADE),
    ("codex", "Codex", rgb(0x4fb99f), rgb(0x3b8c78)),
    ("gemini", "Gemini", rgb(0x6f9cf5), rgb(0x5276bd)),
    ("copilot", "Copilot", rgb(0xb18cf0), rgb(0x8668b8)),
    ("cursor", "Cursor", rgb(0xc4c4cc), rgb(0x93939b)),
    ("qwen", "Qwen", rgb(0xe07fc0), rgb(0xab5f92)),
    ("opencode", "OpenCode", rgb(0xe3b95a), rgb(0xad8c42)),
];
const OTHER: (Pixel, Pixel) = (rgb(0x8fc46a), rgb(0x6b944f));

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Ai(String);

impl Default for Ai {
    fn default() -> Ai {
        Ai(CLAUDE.into())
    }
}

impl Ai {
    pub fn new(key: &str) -> Ai {
        Ai(key.into())
    }

    pub fn is_claude(&self) -> bool {
        self.0 == CLAUDE
    }

    /// One that is not known is shown as it is called, with a capital letter.
    pub fn name(&self) -> String {
        if let Some(known) = KNOWN.iter().find(|known| known.0 == self.0) {
            return known.1.into();
        }
        let mut letters = self.0.chars();
        letters.next().map(|first| first.to_ascii_uppercase()).into_iter().chain(letters).collect()
    }

    /// Dresses the mascot in its color.
    pub fn paint(&self, mut scene: Image) -> Image {
        let known = KNOWN.iter().find(|known| known.0 == self.0);
        let (light, shade) = known.map_or(OTHER, |known| (known.2, known.3));
        for pixel in &mut scene.pixels {
            *pixel = match *pixel {
                ORANGE => light,
                SHADE => shade,
                other => other,
            };
        }
        scene
    }
}

#[test]
fn names() {
    assert_eq!(Ai::new("codex").name(), "Codex");
    assert_eq!(Ai::new("aider").name(), "Aider");
    assert!(Ai::default().is_claude());
}
