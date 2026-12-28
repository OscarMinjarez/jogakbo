//! The days that are celebrated.
use super::{korean, Date};
use crate::lang::{self, tr};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Holiday {
    NewYear,
    ThreeKings,
    Seollal,
    Valentine,
    Children,
    Mothers,
    Independence,
    Hangul,
    Chuseok,
    Halloween,
    DayOfTheDead,
    Christmas,
}

/// Whose holidays they are, besides those of almost everywhere.
#[derive(Clone, Copy, Default)]
pub struct Holidays {
    is_off: bool,
    mexican: bool,
    korean: bool,
}

impl Holidays {
    /// "no", "world", "mx", "kr" or several of them; otherwise, those of the language.
    pub fn parse(value: Option<&str>) -> Holidays {
        let value = value.unwrap_or("auto");
        let has = |name: &str| value.split([',', ' ']).any(|part| part == name);
        if has("auto") {
            let language = lang::LANGUAGES[lang::current()];
            return Holidays { is_off: false, mexican: language == "es", korean: language == "ko" };
        }
        Holidays { is_off: has("no"), mexican: has("mx"), korean: has("kr") }
    }

    pub fn at(self, date: Date) -> Option<Holiday> {
        if self.is_off {
            return None;
        }
        let mexican = self.mexican.then(|| mexican(date)).flatten();
        let korean = self.korean.then(|| korean(date)).flatten();
        mexican.or(korean).or_else(|| of_everybody(date))
    }
}

fn of_everybody(date: Date) -> Option<Holiday> {
    match date.in_year() {
        101 | 1231 => Some(Holiday::NewYear),
        214 => Some(Holiday::Valentine),
        1025..=1031 => Some(Holiday::Halloween),
        1201..=1230 => Some(Holiday::Christmas),
        _ => None,
    }
}

fn mexican(date: Date) -> Option<Holiday> {
    match date.in_year() {
        102..=106 => Some(Holiday::ThreeKings),
        430 => Some(Holiday::Children),
        510 => Some(Holiday::Mothers),
        913..=916 => Some(Holiday::Independence),
        1101 | 1102 => Some(Holiday::DayOfTheDead),
        _ => None,
    }
}

fn korean(date: Date) -> Option<Holiday> {
    match date.in_year() {
        _ if korean::is_seollal(date) => Some(Holiday::Seollal),
        _ if korean::is_chuseok(date) => Some(Holiday::Chuseok),
        505 => Some(Holiday::Children),
        1009 => Some(Holiday::Hangul),
        _ => None,
    }
}

impl Holiday {
    pub const ALL: [Holiday; 12] = [
        Holiday::NewYear,
        Holiday::ThreeKings,
        Holiday::Seollal,
        Holiday::Valentine,
        Holiday::Children,
        Holiday::Mothers,
        Holiday::Independence,
        Holiday::Hangul,
        Holiday::Chuseok,
        Holiday::Halloween,
        Holiday::DayOfTheDead,
        Holiday::Christmas,
    ];

    /// What the cat wishes.
    pub fn greeting(self) -> &'static str {
        match self {
            Holiday::NewYear => tr("Happy New Year"),
            Holiday::ThreeKings => tr("Three Kings"),
            Holiday::Seollal => tr("Happy Seollal"),
            Holiday::Valentine => tr("With love"),
            Holiday::Children => tr("Children's Day"),
            Holiday::Mothers => tr("Mother's Day"),
            Holiday::Independence => tr("Viva Mexico!"),
            Holiday::Hangul => tr("Hangul Day"),
            Holiday::Chuseok => tr("Happy Chuseok"),
            Holiday::Halloween => tr("Boo!"),
            Holiday::DayOfTheDead => tr("Day of the Dead"),
            Holiday::Christmas => tr("Happy holidays"),
        }
    }
}

#[test]
fn of_each_place() {
    let at = |places: &str, month, day| Holidays::parse(Some(places)).at(Date { year: 2027, month, day });
    assert_eq!(at("world", 12, 25), Some(Holiday::Christmas));
    assert_eq!((at("world", 9, 16), at("mx", 9, 16)), (None, Some(Holiday::Independence)));
    assert_eq!((at("mx", 2, 7), at("mx, kr", 2, 7)), (None, Some(Holiday::Seollal)));
    assert_eq!((at("mx", 10, 31), at("mx", 11, 1)), (Some(Holiday::Halloween), Some(Holiday::DayOfTheDead)));
    assert_eq!(at("no", 12, 25), None);
}
