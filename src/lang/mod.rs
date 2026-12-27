//! On-screen text in English, Spanish and Korean. The English text is the key.
mod texts;

pub use texts::HELP;

use std::env;
use std::fmt::Display;
use std::sync::atomic::{AtomicUsize, Ordering};
use texts::TEXTS;

/// In the order of the columns of the table.
pub const LANGUAGES: [&str; 3] = ["en", "es", "ko"];
static LANGUAGE: AtomicUsize = AtomicUsize::new(0);

/// Picks the configured language; with auto, the one of the system, or English.
pub fn set(configured: Option<&str>) {
    let configured = configured.filter(|&name| name != "auto").and_then(find);
    let language = configured.or_else(|| find(&system_language()?)).unwrap_or(0);
    LANGUAGE.store(language, Ordering::Relaxed);
}

/// Position of a language, from a name such as "es_MX.UTF-8".
fn find(name: &str) -> Option<usize> {
    LANGUAGES.iter().position(|language| name.to_lowercase().starts_with(language))
}

fn system_language() -> Option<String> {
    let variables = ["LC_ALL", "LC_MESSAGES", "LANG"].into_iter().filter_map(|name| env::var(name).ok());
    variables.into_iter().find(|value| !value.is_empty()).or_else(crate::platform::language)
}

pub fn current() -> usize {
    LANGUAGE.load(Ordering::Relaxed)
}

pub fn tr(english: &'static str) -> &'static str {
    let Some(text) = TEXTS.iter().find(|text| text.0 == english) else { return english };
    [text.0, text.1, text.2][current()]
}

/// The same for a text that comes from a file. If it is not known, it stays as it is.
pub fn translate(text: &str) -> String {
    let known = TEXTS.iter().find(|known| known.0 == text);
    known.map_or(text, |known| tr(known.0)).to_string()
}

/// Translates and replaces each {} with the next value.
pub fn fill(english: &'static str, values: &[&dyn Display]) -> String {
    let mut parts = tr(english).split("{}");
    let mut text = parts.next().unwrap_or("").to_string();
    for (i, part) in parts.enumerate() {
        if let Some(value) = values.get(i) {
            text += &value.to_string();
        }
        text += part;
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, path::Path};

    /// All the code except this folder.
    fn read_code(folder: &Path) -> String {
        let mut code = String::new();
        for path in fs::read_dir(folder).unwrap().map(|entry| entry.unwrap().path()) {
            if path.is_dir() && !path.ends_with("lang") {
                code += &read_code(&path);
            } else if path.is_file() {
                code += &fs::read_to_string(path).unwrap();
            }
        }
        code
    }

    fn is_translated(english: &str) -> bool {
        TEXTS.iter().any(|text| text.0 == english)
    }

    #[test]
    fn every_text_is_translated() {
        let code = read_code(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"));
        let mut found = 0;
        for call in ["tr(", "fill("] {
            for (i, _) in code.match_indices(call) {
                let is_other_name = code[..i].ends_with(|c: char| c.is_alphanumeric() || c == '_');
                let Some(text) = code[i + call.len()..].trim_start().strip_prefix('"') else { continue };
                if !is_other_name {
                    let text = text.split('"').next().unwrap();
                    assert!(is_translated(text), "{text}");
                    found += 1;
                }
            }
        }
        assert!(found > 30, "{found}");
        for state in crate::tiles::claude::STATES {
            assert!(is_translated(state.1), "{}", state.1);
        }
    }

    #[test]
    fn translations_fit_their_text() {
        let font = crate::graphics::font::small();
        for (i, (english, spanish, korean)) in TEXTS.iter().enumerate() {
            let values = |text: &str| text.matches("{}").count();
            assert!(values(english) == values(spanish) && values(english) == values(korean), "{english}");
            assert!(TEXTS[..i].iter().all(|text| text.0 != *english), "{english}");
            for line in [english, spanish, korean].into_iter().flat_map(|text| text.lines()) {
                assert!(line.chars().all(|letter| font.has(letter)), "{line}");
            }
        }
    }
}
