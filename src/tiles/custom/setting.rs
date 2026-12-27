//! What can be chosen in a tile, or in a theme. Whoever has settings only declares them: the
//! options on the screen, the keyboard and the file come from here.

pub struct Setting {
    /// Its name in the file.
    pub key: String,
    pub label: String,
    pub kind: Kind,
    /// Its value if it is not in the file.
    pub usual: String,
}

pub enum Kind {
    /// Written with the keyboard.
    Text { example: String, is_required: bool },
    /// Few values, all of them in sight: the value and its label.
    Choice(Vec<(String, String)>),
    /// Many of them, one by one.
    Steps(Vec<(String, String)>),
    /// One of the colors of the theme.
    Color,
    /// Any color.
    Tint,
    /// It is chosen in another screen. The label is that of having none.
    Pick(Gallery, String),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Gallery {
    Images,
    Actions,
    Themes,
}

impl Setting {
    pub fn new(key: &str, label: &str, usual: &str, kind: Kind) -> Setting {
        Setting { key: key.into(), label: label.into(), usual: usual.into(), kind }
    }

    pub fn text(key: &str, label: &str, example: &str) -> Setting {
        Setting::new(key, label, "", Kind::Text { example: example.into(), is_required: false })
    }

    pub fn required(mut self) -> Setting {
        if let Kind::Text { is_required, .. } = &mut self.kind {
            *is_required = true;
        }
        self
    }

    /// The first value is the usual one.
    pub fn choice(key: &str, label: &str, values: &[(&str, &str)]) -> Setting {
        Setting::new(key, label, values[0].0, Kind::Choice(owned(values)))
    }

    pub fn steps(key: &str, label: &str, usual: &str, values: Vec<(String, String)>) -> Setting {
        Setting::new(key, label, usual, Kind::Steps(values))
    }

    pub fn pick(key: &str, label: &str, gallery: Gallery, none: &str) -> Setting {
        Setting::new(key, label, "", Kind::Pick(gallery, none.into()))
    }

    /// The same inside of something else: "what" in "tap" is "tap.what".
    pub fn inside(mut self, of: &str) -> Setting {
        self.key = format!("{of}.{}", self.key);
        self
    }
}

fn owned(values: &[(&str, &str)]) -> Vec<(String, String)> {
    values.iter().map(|(value, label)| (value.to_string(), label.to_string())).collect()
}
