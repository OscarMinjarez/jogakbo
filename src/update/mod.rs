//! New versions: they are published on GitHub. The dock looks once a day and only says that there
//! is one; `jogakbo update` installs it.
pub mod download;

use crate::config::Config;
use crate::lang::{fill, tr};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use std::{env, thread};

const REPOSITORY: &str = "https://github.com/OscarMinjarez/jogakbo";
const CURRENT: &str = env!("CARGO_PKG_VERSION");
const DAY: Duration = Duration::from_secs(24 * 3600);

/// Three numbers.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
struct Version([u32; 3]);

impl Version {
    /// Only digits and dots: what arrives from the network is shown on the screen.
    fn parse(text: &str) -> Option<Version> {
        let mut numbers = [0; 3];
        let mut parts = text.trim().split('.');
        for number in &mut numbers {
            let part = parts.next()?;
            let is_number = (1..=4).contains(&part.len()) && part.bytes().all(|byte| byte.is_ascii_digit());
            *number = part.parse().ok().filter(|_| is_number)?;
        }
        parts.next().is_none().then_some(Version(numbers))
    }

    fn to_text(self) -> String {
        self.0.map(|number| number.to_string()).join(".")
    }
}

/// Looks for new versions in its own thread, unless `updates = no`.
#[derive(Default)]
pub struct Checker(Arc<Mutex<Option<Version>>>);

impl Checker {
    pub fn start(config: &Config) -> Checker {
        let checker = Checker::default();
        if config.get("updates") != Some("no") {
            let found = checker.0.clone();
            thread::spawn(move || loop {
                if let Some(version) = find_newer() {
                    *found.lock().unwrap() = Some(version);
                }
                thread::sleep(DAY);
            });
        }
        checker
    }

    /// What to say if there is a new version.
    pub fn notice(&self) -> Option<String> {
        let version = (*self.0.lock().unwrap())?;
        Some(fill("New version {}: jogakbo update", &[&version.to_text()]))
    }
}

/// None if this is the latest one, or there is no way to know.
fn find_newer() -> Option<Version> {
    latest().filter(|&latest| Some(latest) > Version::parse(CURRENT))
}

/// The list of GitHub knows it at once; the link to the latest one can take some minutes, but it
/// has no limit of questions.
fn latest() -> Option<Version> {
    let repository = repository();
    from_list(&repository).or_else(|| {
        Version::parse(&download::text(&format!("{repository}/releases/latest/download/version.txt"))?)
    })
}

fn from_list(repository: &str) -> Option<Version> {
    let name = repository.strip_prefix("https://github.com/")?;
    let text = download::text(&format!("https://api.github.com/repos/{name}/releases/latest"))?;
    tag(&text)
}

fn tag(release: &str) -> Option<Version> {
    let release: serde_json::Value = serde_json::from_str(release).ok()?;
    Version::parse(release["tag_name"].as_str()?.strip_prefix('v')?)
}

/// Another one can be used, for tests or copies of the project.
fn repository() -> String {
    env::var("JOGAKBO_URL").unwrap_or_else(|_| REPOSITORY.into())
}

/// update: installs the latest version in the place of this one.
pub fn update() -> Result<(), String> {
    let latest = latest().ok_or(tr("Cannot check for new versions"))?;
    if Some(latest) <= Version::parse(CURRENT) {
        println!("{}", fill("Jogakbo {} is the latest version", &[&CURRENT]));
        return Ok(());
    }
    if download::run_installer(&repository())? {
        Ok(())
    } else {
        Err(tr("The new version was not installed").into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions() {
        assert!(Version::parse("0.10.0\n") > Version::parse("0.9.12"));
        assert_eq!(Version::parse("1.2.3").unwrap().to_text(), "1.2.3");
        for wrong in ["", "1.2", "1.2.3.4", "v1.2.3", "1.2.+3", "1.2.3-beta", "<html>", "1.2.99999"] {
            assert_eq!(Version::parse(wrong), None, "{wrong}");
        }
        assert!(Version::parse(CURRENT).is_some());
    }

    #[test]
    fn tags() {
        assert_eq!(tag(r#"{"tag_name":"v1.2.3"}"#), Version::parse("1.2.3"));
        for wrong in [r#"{"message":"rate limit"}"#, r#"{"tag_name":"1.2.3"}"#, "<html>"] {
            assert_eq!(tag(wrong), None);
        }
    }

    #[test]
    fn notice() {
        let checker = Checker::default();
        assert_eq!(checker.notice(), None);
        *checker.0.lock().unwrap() = Version::parse("9.8.7");
        assert!(checker.notice().unwrap().contains("9.8.7"));
    }
}
