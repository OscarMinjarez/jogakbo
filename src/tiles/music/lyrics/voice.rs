//! From the lyrics, whether somebody is singing and how the mouth is. The sound is not needed for it.
use super::lines::Lines;

/// A line is not sung slower than this: what is left of its time is music without a voice.
const SLOWEST_SYLLABLE: f64 = 0.5;
/// The part of a syllable in which the mouth is open. Those that are too short are not separated.
const OPEN_PART: f64 = 0.7;
const SHORT_SYLLABLE: f64 = 0.2;
/// When there is time left, the last one is held for this long at most, if it is worth it.
const LONGEST_NOTE: f64 = 1.5;
const SHORTEST_NOTE: f64 = 0.6;
/// To breathe before the next line.
const BREATH_SECONDS: f64 = 0.3;
/// Whoever sings gets ready this long before a line, and does not rest in a pause shorter than this.
const READY_SECONDS: f64 = 0.4;
const SHORT_PAUSE: f64 = 1.5;

const FIRST_HANGUL: u32 = '가' as u32;
/// Of its 21 vowels, those that open the mouth: ㅏ ㅐ ㅑ ㅒ ㅓ ㅕ ㅘ ㅙ.
const WIDE_HANGUL: [u32; 8] = [0, 1, 2, 3, 4, 6, 9, 10];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mouth {
    Closed,
    Small,
    Wide,
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Voice {
    /// There are no lyrics with times.
    #[default]
    Unknown,
    /// Only the instruments sound.
    Quiet,
    Singing(Mouth),
    /// A long note at the end of a line.
    Holding(Mouth),
}

impl Lines {
    pub fn voice(&self, position: f64) -> Voice {
        let next = self.next_sung(position).map_or(f64::INFINITY, |start| start - position);
        let is_ready = next <= READY_SECONDS;
        let rest = if is_ready { Voice::Singing(Mouth::Closed) } else { Voice::Quiet };
        let Some((start, text, end)) = self.current(position).filter(|(_, text, _)| !text.is_empty()) else {
            return rest;
        };
        let mouths = syllables(text);
        let each = ((end - start) / mouths.len() as f64).min(SLOWEST_SYLLABLE);
        let sung = (position - start) / each;
        let Some(&mouth) = mouths.get(sung as usize) else {
            let sung_until = start + each * mouths.len() as f64;
            let note = (end - BREATH_SECONDS - sung_until).min(LONGEST_NOTE);
            if note >= SHORTEST_NOTE && position < sung_until + note {
                return Voice::Holding(mouths[mouths.len() - 1]);
            }
            let is_short = next + (sung - mouths.len() as f64) * each <= SHORT_PAUSE;
            return if is_short { Voice::Singing(Mouth::Closed) } else { rest };
        };
        let is_open = each < SHORT_SYLLABLE || sung.fract() < OPEN_PART;
        Voice::Singing(if is_open { mouth } else { Mouth::Closed })
    }
}

/// How the mouth is in each one: a group of vowels or, in Korean, a letter. At least one.
fn syllables(text: &str) -> Vec<Mouth> {
    let mut mouths = vec![];
    let mut is_vowel_before = false;
    for letter in text.chars().flat_map(char::to_lowercase) {
        let hangul = hangul_vowel(letter);
        let Some(mouth) = hangul.or_else(|| latin_vowel(letter)) else {
            is_vowel_before = false;
            continue;
        };
        match mouths.last_mut() {
            Some(last) if is_vowel_before && hangul.is_none() => {
                if mouth == Mouth::Wide {
                    *last = mouth;
                }
            }
            _ => mouths.push(mouth),
        }
        is_vowel_before = hangul.is_none();
    }
    if mouths.is_empty() {
        mouths.push(Mouth::Small);
    }
    mouths
}

fn latin_vowel(letter: char) -> Option<Mouth> {
    match letter {
        'a' | 'á' | 'à' | 'â' | 'ä' | 'ã' | 'å' | 'o' | 'ó' | 'ò' | 'ô' | 'ö' | 'õ' => {
            Some(Mouth::Wide)
        }
        'e' | 'é' | 'è' | 'ê' | 'ë' | 'i' | 'í' | 'ì' | 'î' | 'ï' | 'u' | 'ú' | 'ù' | 'û' | 'ü' | 'y' => {
            Some(Mouth::Small)
        }
        _ => None,
    }
}

fn hangul_vowel(letter: char) -> Option<Mouth> {
    if !('가'..='힣').contains(&letter) {
        return None;
    }
    let vowel = (letter as u32 - FIRST_HANGUL) / 28 % 21;
    Some(if WIDE_HANGUL.contains(&vowel) { Mouth::Wide } else { Mouth::Small })
}

#[cfg(test)]
mod tests {
    use super::Mouth::*;
    use super::*;
    use crate::graphics::font;

    #[test]
    fn mouths_of_a_text() {
        assert_eq!(syllables("Querida"), [Small, Small, Wide]);
        assert_eq!(syllables("The winner"), [Small, Small, Small]);
        assert_eq!(syllables("사랑 구"), [Wide, Wide, Small]);
        assert_eq!(syllables("Mmm..."), [Small]);
    }

    #[test]
    fn it_only_sings_when_there_is_a_voice() {
        let text = "[00:10.00] la la\n[00:20.00] la la la la\n[00:22.00] si\n[00:30.00]";
        let lines = Lines::parse(text, &font::small()).unwrap();
        for (position, voice) in [
            (0.0, Voice::Quiet),
            (9.7, Voice::Singing(Closed)),
            (10.1, Voice::Singing(Wide)),
            (10.4, Voice::Singing(Closed)),
            (10.6, Voice::Singing(Wide)),
            (11.5, Voice::Holding(Wide)),
            (13.0, Voice::Quiet),
            (19.8, Voice::Singing(Closed)),
            (21.6, Voice::Singing(Wide)),
            (22.1, Voice::Singing(Small)),
            (25.0, Voice::Quiet),
            (31.0, Voice::Quiet),
        ] {
            assert_eq!(lines.voice(position), voice, "{position}");
        }
    }

    #[test]
    fn the_chorus_is_what_is_repeated() {
        let text = "[00:10.00] one\n[00:20.00] la\n[00:30.00] two\n[00:40.00] la\n[00:50.00] three";
        let lines = Lines::parse(text, &font::small()).unwrap();
        let found = [5.0, 15.0, 25.0, 35.0, 45.0, 55.0].map(|position| lines.is_chorus(position).unwrap());
        assert_eq!(found, [false, false, true, true, true, false]);
        assert_eq!(Lines::parse("[00:10.00] one", &font::small()).unwrap().is_chorus(12.0), None);
    }

    #[test]
    fn a_short_pause_is_part_of_the_song() {
        let lines = Lines::parse("[00:10.00] la la\n[00:11.70] la", &font::small()).unwrap();
        assert_eq!(lines.voice(11.2), Voice::Singing(Closed));
    }
}
