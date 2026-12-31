//! How many sing: one, two or a whole group.
use super::lyrics::artist_names;
use super::style::is_one_act;
use super::Style;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Company {
    Alone,
    Duet,
    /// Of those that dance all at once.
    Group,
}

/// How titles say that somebody else sings: "Song (feat. Somebody)".
const GUESTS: [&str; 6] = ["(feat", "[feat", "(ft.", "(con ", "(with ", " feat. "];
/// "Song (con letra)".
const NOT_GUESTS: [&str; 4] = ["letra", "lyrics", "subt", "orchestra"];

impl Company {
    pub fn new(title: &str, artist: &str, style: Option<Style>) -> Company {
        let title = title.to_lowercase();
        let is_name = |rest: &str| !NOT_GUESTS.iter().any(|word| rest.trim_start().starts_with(word));
        let has_guest =
            GUESTS.iter().any(|guest| title.split_once(guest).is_some_and(|(_, rest)| is_name(rest)));
        match style {
            _ if has_guest => Company::Duet,
            Some(Style::KpopBoys | Style::KpopGirls) => Company::Group,
            // some have a name with several parts, such as "Earth, Wind & Fire"
            _ if artist_names(artist).len() > 1 && !is_one_act(artist) => Company::Duet,
            _ => Company::Alone,
        }
    }
}

#[test]
fn who_sings() {
    for (title, artist, style, company) in [
        ("Amor eterno", "Juan Gabriel", None, Company::Alone),
        ("Déjame vivir", "Juan Gabriel, Rocío Dúrcal", None, Company::Duet),
        ("Song (feat. Somebody)", "Someone", None, Company::Duet),
        ("Consentida", "Someone", None, Company::Alone),
        ("Querida (Con letra)", "Juan Gabriel", None, Company::Alone),
        ("TT", "TWICE", Some(Style::KpopGirls), Company::Group),
        ("September", "Earth, Wind & Fire", None, Company::Alone),
    ] {
        assert_eq!(Company::new(title, artist, style), company, "{title}");
    }
}
