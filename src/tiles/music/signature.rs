//! Songs that everybody dances in the same way, whatever their style is.
use super::lyrics::Lines;
use super::Style;
use unicode_normalization::UnicodeNormalization;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Signature {
    WhatIsLove,
    Tt,
    CheerUp,
    Gee,
    SorrySorry,
    DduDu,
    GangnamStyle,
    Macarena,
    PayasoDeRodeo,
    Asereje,
    Ymca,
    Thriller,
    StayinAlive,
    BillieJean,
    SingleLadies,
}

/// Where the song is.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Part {
    /// There are no lyrics with times.
    Unknown,
    Verse,
    Chorus,
    /// What everybody waits for, and since how many seconds ago, if it is that short.
    Hook(Option<f64>),
    /// Its steps are known for all the song: the second of the recording that they follow.
    At(f64),
}

/// Another recording would not last about the same.
const MAX_DIFFERENCE: f64 = 3.0;
/// From the line of the hook.
const HOOK_SECONDS: f64 = 3.5;

/// The song and its artist, without accents or punctuation. Other ways to write them go after a ";".
const SONGS: &[(Signature, &str, &str)] = &[
    (Signature::WhatIsLove, "what is love", "twice; 트와이스"),
    (Signature::Tt, "tt", "twice; 트와이스"),
    (Signature::CheerUp, "cheer up", "twice; 트와이스"),
    (Signature::Gee, "gee", "girls generation; snsd; 소녀시대"),
    (Signature::SorrySorry, "sorry sorry; 쏘리 쏘리", "super junior; 슈퍼주니어"),
    (Signature::DduDu, "ddu du ddu du; 뚜두뚜두", "blackpink; 블랙핑크"),
    (Signature::GangnamStyle, "gangnam style; 강남스타일", "psy; 싸이"),
    (Signature::Macarena, "macarena", "los del rio"),
    (Signature::PayasoDeRodeo, "payaso de rodeo", "caballo dorado"),
    (Signature::Asereje, "asereje; ketchup song", "las ketchup"),
    (Signature::Ymca, "y m c a; ymca", "village people"),
    (Signature::Thriller, "thriller", "michael jackson"),
    (Signature::StayinAlive, "stayin alive; staying alive", "bee gees"),
    (Signature::BillieJean, "billie jean; smooth criminal", "michael jackson"),
    (Signature::SingleLadies, "single ladies", "beyonce"),
];

impl Signature {
    /// Only when their artist sings them. Videos usually have the name in the title.
    pub fn new(title: &str, artist: &str) -> Option<Signature> {
        let title = words(title);
        let singer = words(artist) + &title;
        let found = SONGS.iter().find(|(_, song, artist)| is_in(&title, song) && is_in(&singer, artist));
        found.map(|(signature, ..)| *signature)
    }

    #[cfg(test)]
    pub fn all() -> impl Iterator<Item = Signature> {
        SONGS.iter().map(|(signature, ..)| *signature)
    }

    /// The words with which its famous steps go. Without them, they are for all the chorus.
    fn hook(self) -> Option<&'static str> {
        match self {
            Signature::WhatIsLove => Some("what is love"),
            Signature::Tt => Some("tt"),
            Signature::CheerUp => Some("shy shy shy"),
            Signature::Gee => Some("gee gee"),
            Signature::SorrySorry => Some("sorry sorry; 쏘리 쏘리"),
            Signature::DduDu => Some("ddu du; 뚜두뚜두"),
            Signature::Ymca => Some("y m c a; ymca"),
            Signature::SingleLadies => Some("put a ring; single ladies"),
            _ => None,
        }
    }

    /// When the words of the hook are sung for the first time, if there are steps for all the song. With them
    /// it is known where any other recording is, although it starts later.
    fn first_hook(self) -> Option<f64> {
        (self == Signature::WhatIsLove).then_some(7.1)
    }

    /// How long the recording lasts, if there are steps for all of it.
    fn length(self) -> Option<f64> {
        (self == Signature::WhatIsLove).then_some(208.0)
    }

    /// lines: the lyrics, if it is known when each one is sung. Those of a video are not looked for, but if it
    /// lasts the same as the recording, it is the same one.
    pub fn part(self, lines: Option<&Lines>, position: f64, duration: f64) -> Part {
        let Some(lines) = lines else {
            let is_same = self.length().is_some_and(|length| (length - duration).abs() <= MAX_DIFFERENCE);
            return if is_same { Part::At(position) } else { Part::Unknown };
        };
        let is_hook = |text: &str| self.hook().is_some_and(|hook| is_in(&words(text), hook));
        let is_chorus = lines.is_chorus(position);
        if !lines.has(is_hook) {
            return match is_chorus {
                None => Part::Unknown,
                Some(true) => Part::Hook(None),
                Some(false) => Part::Verse,
            };
        }
        if let (Some(first), Some(start)) = (self.first_hook(), lines.first(is_hook)) {
            return Part::At((position - start + first).max(0.0));
        }
        match lines.since(position, is_hook).filter(|since| *since < HOOK_SECONDS) {
            Some(since) => Part::Hook(Some(since)),
            None if is_chorus == Some(true) => Part::Chorus,
            None => Part::Verse,
        }
    }

    /// If it is not known from its artist.
    pub fn style(self) -> Style {
        match self {
            Signature::WhatIsLove | Signature::Tt | Signature::CheerUp => Style::KpopGirls,
            Signature::Gee | Signature::DduDu => Style::KpopGirls,
            Signature::SorrySorry => Style::KpopBoys,
            Signature::GangnamStyle => Style::Kpop,
            Signature::PayasoDeRodeo => Style::Country,
            Signature::Ymca | Signature::StayinAlive => Style::Disco,
            Signature::Macarena | Signature::Asereje | Signature::SingleLadies => Style::Pop,
            Signature::Thriller | Signature::BillieJean => Style::Funk,
        }
    }
}

/// names: separated by ";".
fn is_in(text: &str, names: &str) -> bool {
    names.split(';').any(|name| text.contains(&words(name)))
}

/// In lowercase, with a space around each one: " what is love ".
fn words(text: &str) -> String {
    const ACCENTS: std::ops::RangeInclusive<char> = '\u{300}'..='\u{36f}';
    let plain = text.nfkd().filter(|letter| !ACCENTS.contains(letter)).flat_map(char::to_lowercase);
    let plain: String = plain.map(|letter| if letter.is_alphanumeric() { letter } else { ' ' }).collect();
    let words: Vec<&str> = plain.split_whitespace().collect();
    format!(" {} ", words.join(" "))
}

#[test]
fn the_famous_steps_go_with_their_words() {
    let text = "[00:10.00] one\n[00:20.00] know\n[00:22.00] TT\n[00:23.00] know\n[00:30.00] end";
    let lines = Lines::parse(text, &crate::graphics::font::small()).unwrap();
    let part = |signature: Signature, position| signature.part(Some(&lines), position, 0.0);
    assert_eq!(part(Signature::Tt, 12.0), Part::Verse);
    assert_eq!(part(Signature::Tt, 21.0), Part::Chorus);
    assert_eq!(part(Signature::Tt, 24.0), Part::Hook(Some(2.0)));
    assert_eq!(part(Signature::Tt, 26.0), Part::Chorus);
    // in a video that starts ten seconds later
    let text = "[00:17.10] What is love?\n[01:02.34] What is love?";
    let video = Lines::parse(text, &crate::graphics::font::small()).unwrap();
    let Part::At(at) = Signature::WhatIsLove.part(Some(&video), 62.34, 218.0) else { panic!() };
    assert!((at - 52.34).abs() < 0.01);
    // without words of its own
    assert_eq!(part(Signature::Macarena, 21.0), Part::Hook(None));
    assert_eq!(part(Signature::Macarena, 31.0), Part::Verse);
    assert_eq!(Signature::Tt.part(None, 21.0, 208.0), Part::Unknown);
    // a video of its dance, without lyrics
    assert_eq!(Signature::WhatIsLove.part(None, 21.0, 208.1), Part::At(21.0));
    assert_eq!(Signature::WhatIsLove.part(None, 21.0, 230.0), Part::Unknown);
}

#[test]
fn only_those_songs() {
    for (title, artist, expected) in [
        ("What is Love?", "TWICE", Some(Signature::WhatIsLove)),
        ("What Is Love", "Haddaway", None),
        ("TT", "TWICE", Some(Signature::Tt)),
        ("TTT", "TWICE", None),
        ("TWICE \"TT\" M/V", "JYP Entertainment", Some(Signature::Tt)),
        ("Y.M.C.A.", "Village People", Some(Signature::Ymca)),
        ("Aserejé (The Ketchup Song)", "Las Ketchup", Some(Signature::Asereje)),
        ("뚜두뚜두 (DDU-DU DDU-DU)", "BLACKPINK", Some(Signature::DduDu)),
        ("TWICE - 'What is Love?' Dance Practice Mirrored [4K]", "Somebody", Some(Signature::WhatIsLove)),
        ("PSY - GANGNAM STYLE(강남스타일) M/V", "officialpsy", Some(Signature::GangnamStyle)),
        ("Payaso de Rodeo - En Vivo", "Caballo Dorado", Some(Signature::PayasoDeRodeo)),
        ("Single Ladies (Put a Ring on It)", "Beyoncé", Some(Signature::SingleLadies)),
        ("Feel Special", "TWICE", None),
    ] {
        assert_eq!(Signature::new(title, artist), expected, "{title}");
    }
}
