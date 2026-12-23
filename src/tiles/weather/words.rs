//! Understands the words that Windows uses for the weather.
use super::Kind;
use crate::lang::{self, tr};
use unicode_normalization::{char::is_combining_mark, UnicodeNormalization};

/// Pieces of words, in the order of the languages of the dock: English, Spanish and Korean.
type Words = [&'static [&'static str]; 3];

/// The most specific ones go first.
const WORDS: [(Kind, Words); 8] = [
    (Kind::Storm, [&["thunder", "storm"], &["torment", "electric"], &["뇌우", "천둥", "폭풍"]]),
    (
        Kind::Snow,
        [&["snow", "sleet", "hail", "flurr"], &["niev", "nevad", "aguanieve", "granizo"], &["눈", "우박"]],
    ),
    (Kind::Drizzle, [&["drizzle"], &["llovizna"], &["이슬비"]]),
    (Kind::Rain, [&["rain", "shower"], &["lluvia", "chubasc", "aguacer"], &["소나기", "비"]]),
    (
        Kind::Fog,
        [
            &["fog", "mist", "haz", "smok", "dust"],
            &["niebla", "neblina", "bruma", "calima", "humo", "polvo"],
            &["안개", "연무", "황사", "먼지"],
        ],
    ),
    (
        Kind::Partly,
        [
            &["partly", "mostly clear", "mostly sunny"],
            &["parcial", "algo", "algun", "intervalos", "mayormente despejado", "mayormente soleado"],
            &["구름 조금", "대체로 맑음", "부분적"],
        ],
    ),
    (Kind::Cloudy, [&["cloud", "overcast"], &["nub", "cubierto"], &["흐림", "구름"]]),
    (Kind::Clear, [&["clear", "sun"], &["despejad", "solead", "sol"], &["맑음", "화창"]]),
];

/// The kind of weather and the language of the text.
pub fn kind(text: &str) -> (Kind, usize) {
    let text: String = text.to_lowercase().nfkd().filter(|&c| !is_combining_mark(c)).nfc().collect();
    for (kind, languages) in WORDS {
        let matches = |words: &&[&str]| words.iter().any(|word| text.contains(word));
        if let Some(language) = languages.iter().position(matches) {
            return (kind, language);
        }
    }
    (Kind::Cloudy, lang::current())
}

/// The same words if they are already in the language of the dock; if not, a short equivalent.
pub fn translate(text: &str, is_day: bool) -> String {
    let (kind, language) = kind(text);
    if language == lang::current() {
        return text.to_string();
    }
    let text = match kind {
        Kind::Storm => tr("Thunderstorm"),
        Kind::Snow => tr("Snow"),
        Kind::Drizzle => tr("Drizzle"),
        Kind::Rain => tr("Rain"),
        Kind::Fog => tr("Fog"),
        Kind::Partly => tr("Partly cloudy"),
        Kind::Cloudy => tr("Cloudy"),
        Kind::Clear if is_day => tr("Sunny"),
        Kind::Clear => tr("Clear"),
    };
    text.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds() {
        for (text, expected) in [
            ("Soleado", Kind::Clear),
            ("Mayormente despejado", Kind::Partly),
            ("Mayormente nublado", Kind::Cloudy),
            ("Tormentas eléctricas aisladas", Kind::Storm),
            ("Lluvia ligera", Kind::Rain),
            ("Mostly sunny", Kind::Partly),
            ("Haze", Kind::Fog),
            ("구름 많음", Kind::Cloudy),
            ("맑음", Kind::Clear),
            ("소나기", Kind::Rain),
            ("", Kind::Cloudy),
        ] {
            assert_eq!(kind(text).0, expected, "{text}");
        }
    }
}
