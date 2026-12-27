//! How everything looks: colors, letters, corners and the shape of the bars. The drawings are
//! not part of it: they are always made of fat pixels.
//! A theme is a file, also those of the program (folder "themes"): that way, anyone can be copied.
//!
//! ```text
//! title = Night
//! style = smooth          # or pixel
//! font = /path/to/a.ttf   # without it, that of the style
//! corners = 20
//! page = #000000          # behind the tiles; the rest of the colors are in Theme
//! ```
use super::font::{self, Font};
use super::palette::*;
use super::Image;
use crate::values::{Folder, Values};
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::Path;
use std::rc::Rc;

pub const USUAL: &str = "pixel";
pub const MAX_CORNERS: usize = 40;

const OWN: [(&str, &str); 6] = [
    (USUAL, include_str!("../../themes/pixel.conf")),
    ("smooth", include_str!("../../themes/smooth.conf")),
    ("light", include_str!("../../themes/light.conf")),
    ("nord", include_str!("../../themes/nord.conf")),
    ("candy", include_str!("../../themes/candy.conf")),
    ("amber", include_str!("../../themes/amber.conf")),
];

pub struct Theme {
    pub is_smooth: bool,
    /// Radius, in pixels.
    pub corners: usize,
    /// Behind the tiles, and a place without one.
    pub page: Pixel,
    pub empty: Pixel,
    /// That of the tiles, and that of their footers and buttons.
    pub background: Pixel,
    pub ground: Pixel,
    pub border: Pixel,
    pub gray: Pixel,
    pub text: Pixel,
    /// What stands out the most.
    pub bright: Pixel,
    pub accent: Pixel,
    pub green: Pixel,
    pub yellow: Pixel,
    pub red: Pixel,
    pub(super) fonts: [Rc<Font>; 3],
}

thread_local! {
    static CURRENT: RefCell<Rc<Theme>> = RefCell::new(Rc::new(Theme::from_values(&own(USUAL).unwrap_or_default())));
}

/// The one that is in use.
pub fn theme() -> Rc<Theme> {
    CURRENT.with(|current| current.borrow().clone())
}

pub fn set(theme: Rc<Theme>) {
    CURRENT.with(|current| *current.borrow_mut() = theme);
}

/// Does something as if another theme were in use.
pub fn with<T>(other: Rc<Theme>, action: impl FnOnce() -> T) -> T {
    let before = theme();
    set(other);
    let result = action();
    set(before);
    result
}

fn own(name: &str) -> Option<Values> {
    OWN.iter().find(|(known, _)| *known == name).map(|(_, text)| Values::parse(text))
}

impl Theme {
    /// What is missing comes from the rest of the colors.
    pub fn from_values(values: &Values) -> Theme {
        let color = |name: &str, usual: Pixel| values.get(name).and_then(parse_color).unwrap_or(usual);
        let is_smooth = values.get("style") != Some("pixel");
        let page = color("page", BLACK);
        let background = color("background", mix(page, WHITE, 10));
        let text = color("text", TEXT);
        let corners = values.get("corners").and_then(|corners| corners.parse().ok()).unwrap_or(0);
        // the file is dropped on the terminal with quotes
        let file = values.get("font").map(|path| path.trim_matches(['\'', '"']));
        Theme {
            is_smooth,
            corners: usize::min(corners, MAX_CORNERS),
            page,
            background,
            text,
            empty: color("empty", mix(page, background, 50)),
            ground: color("ground", mix(background, text, 13)),
            border: color("border", mix(background, text, 22)),
            gray: color("gray", mix(background, text, 50)),
            bright: color("bright", mix(text, if is_light(background) { BLACK } else { WHITE }, 60)),
            accent: color("accent", ORANGE),
            green: color("green", GREEN),
            yellow: color("yellow", YELLOW),
            red: color("red", RED),
            fonts: font::family(is_smooth, file.map(Path::new)),
        }
    }

    /// One of its colors by its name, or any other as #rrggbb.
    pub fn color(&self, name: &str) -> Option<Pixel> {
        Some(match name {
            "white" => self.bright,
            "accent" => self.accent,
            "green" => self.green,
            "yellow" => self.yellow,
            "orange" => ORANGE,
            "red" => self.red,
            "blue" => BLUE,
            "pink" => PINK,
            other => return parse_color(other),
        })
    }
}

/// The names that can be chosen for something of a tile.
pub const COLOR_NAMES: [&str; 8] = ["white", "accent", "green", "yellow", "orange", "red", "pink", "blue"];

/// "#rrggbb".
pub fn parse_color(text: &str) -> Option<Pixel> {
    let digits = text.strip_prefix('#').filter(|digits| digits.len() == 6)?;
    u32::from_str_radix(digits, 16).ok().map(rgb)
}

fn is_light(color: Pixel) -> bool {
    [16, 8, 0].map(|shift| color >> shift & 255).iter().sum::<u32>() > 3 * 128
}

/// The themes there are: those of the program and those of the person, who can also replace one.
pub struct Themes {
    pub folder: Folder,
    /// The ones already made, with the values they come from.
    ready: RefCell<HashMap<String, (Values, Rc<Theme>)>>,
}

impl Themes {
    /// home: the folder with the files of the person.
    pub fn new(home: &Path) -> Themes {
        Themes { folder: Folder::new(home.join("themes")), ready: RefCell::default() }
    }

    pub fn values(&self, name: &str) -> Option<Values> {
        self.folder.load(name).or_else(|| own(name))
    }

    /// The usual one if there is no such theme.
    pub fn find(&self, name: &str) -> Rc<Theme> {
        let values = self.values(name).or_else(|| own(USUAL)).unwrap_or_default();
        if let Some((_, theme)) = self.ready.borrow().get(name).filter(|(before, _)| *before == values) {
            return theme.clone();
        }
        let theme = Rc::new(Theme::from_values(&values));
        self.ready.borrow_mut().insert(name.into(), (values, theme.clone()));
        theme
    }

    /// Name and title: first those of the program.
    pub fn all(&self) -> Vec<(String, String)> {
        let mut all: Vec<(String, String)> =
            OWN.iter().map(|(name, _)| (name.to_string(), self.title(name))).collect();
        for (name, values) in self.folder.load_all() {
            if own(&name).is_none() {
                let title = values.get("title").unwrap_or(&name).to_string();
                all.push((name, title));
            }
        }
        all
    }

    pub fn title(&self, name: &str) -> String {
        let title = self.values(name).and_then(|values| values.get("title").map(String::from));
        title.map_or(name.into(), |title| crate::lang::translate(&title))
    }

    pub fn is_of_the_person(&self, name: &str) -> bool {
        self.folder.load(name).is_some()
    }
}

/// A tile that shows how the theme in use looks.
pub fn sample() -> Image {
    use super::{FOOTER_HEIGHT, TILE_HEIGHT, TILE_WIDTH};
    let theme = theme();
    let mut tile = Image::new(TILE_WIDTH, TILE_HEIGHT, theme.background);
    let title = font::small().line(crate::lang::tr("Clock"), 22, theme.text, CLEAR);
    tile.paste(&title, 12, 8);
    let value = font::big("12:34", TILE_WIDTH - 24, 74, theme.bright);
    tile.paste(&value, (TILE_WIDTH - value.width) / 2, 34 + (74 - value.height) / 2);
    let colors = [theme.accent, theme.green, theme.yellow, theme.red];
    for (i, color) in colors.into_iter().enumerate() {
        tile.pill(12 + i as i32 * 37, 126, 33, 12, color);
    }
    let footer = font::small().centered("Abc 123", TILE_WIDTH, FOOTER_HEIGHT, theme.text, theme.ground);
    tile.paste(&footer, 0, TILE_HEIGHT - FOOTER_HEIGHT);
    tile.round(theme.corners, theme.page);
    tile
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn those_of_the_program() {
        let themes = Themes::new(Path::new("/nonexistent"));
        for (name, title) in themes.all() {
            let values = themes.values(&name).unwrap();
            let keys = [
                "page",
                "empty",
                "background",
                "ground",
                "border",
                "gray",
                "text",
                "bright",
                "accent",
                "green",
                "yellow",
                "red",
            ];
            for (key, value) in keys.into_iter().filter_map(|key| Some((key, values.get(key)?))) {
                assert!(parse_color(value).is_some(), "{name}: {key} = {value}");
            }
            assert!(!title.is_empty());
        }
        let usual = theme();
        assert_eq!((usual.background, usual.ground, usual.bright), (rgb(0x191919), rgb(0x303030), WHITE));
    }

    #[test]
    fn colors_that_are_missing() {
        let light =
            Theme::from_values(&Values::parse("page = #ffffff\nbackground = #f0f0f0\ntext = #333333"));
        assert!(is_light(light.ground) && !is_light(light.bright));
        assert_eq!((parse_color("#12345"), parse_color("red"), parse_color("#zzzzzz")), (None, None, None));
        assert_eq!(light.color("#010203"), Some(rgb(0x010203)));
    }

    #[test]
    fn another_one_for_a_moment() {
        let before = theme().page;
        let other = Rc::new(Theme::from_values(&Values::parse("page = #123456")));
        assert_eq!(with(other, || theme().page), rgb(0x123456));
        assert_eq!(theme().page, before);
    }
}
