//! Does what the tiles of the person ask for when they are touched: opens something or runs a
//! command. They stay open when the dock is closed.
use super::scripts::shell;
use crate::tiles::custom::Start;
use std::io;
#[cfg(unix)]
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

/// Whatever is still open after this is a program that was opened well.
const OPENED: Duration = Duration::from_secs(10);

#[derive(Default)]
pub struct Launcher {
    open: Vec<Open>,
    /// Those that did not even start.
    failed: Vec<String>,
}

struct Open {
    name: String,
    child: Child,
    start: Instant,
    /// It was already said how it went.
    is_told: bool,
}

impl Launcher {
    /// name: that of the tile.
    pub fn start(&mut self, name: String, start: Start) {
        let command = match &start {
            Start::Run(line) => shell(line),
            Start::Open(what) => opener(what),
        };
        match spawn(command) {
            Ok(child) => self.open.push(Open { name, child, start: Instant::now(), is_told: false }),
            Err(_) => self.failed.push(name),
        }
    }

    /// The tiles whose action ended since the last time, and whether it went well.
    pub fn finished(&mut self) -> Vec<(String, bool)> {
        let mut finished: Vec<_> = self.failed.drain(..).map(|name| (name, false)).collect();
        self.open.retain_mut(|open| {
            let status = open.child.try_wait().ok().flatten();
            let result = status.map(|status| status.success());
            let result = result.or((open.start.elapsed() > OPENED).then_some(true));
            if let Some(is_good) = result.filter(|_| !open.is_told) {
                finished.push((open.name.clone(), is_good));
                open.is_told = true;
            }
            status.is_none()
        });
        finished
    }
}

fn spawn(mut command: Command) -> io::Result<Child> {
    command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn()
}

/// A page, a file, a folder or a program.
#[cfg(unix)]
fn opener(what: &str) -> Command {
    use std::os::unix::process::CommandExt;
    let what = what.trim();
    let path = match (what.strip_prefix("~/"), std::env::var_os("HOME")) {
        (Some(rest), Some(home)) => Path::new(&home).join(rest),
        _ => what.into(),
    };
    let system = if cfg!(target_os = "macos") { "open" } else { "xdg-open" };
    let mut command = if path.is_absolute() && path.exists() {
        let mut command = Command::new(system);
        command.arg(path);
        command
    } else if let Some(address) = address(what) {
        let mut command = Command::new(system);
        command.arg(address);
        command
    } else {
        let mut words = what.split_whitespace();
        let mut command = Command::new(words.next().unwrap_or_default());
        command.args(words);
        command
    };
    command.process_group(0);
    command
}

/// None if it is the name of a program.
#[cfg(unix)]
fn address(what: &str) -> Option<String> {
    let first = what.split(['/', '?', ' ']).next().unwrap_or("");
    let ending = first.rsplit_once('.').map_or("", |(_, ending)| ending);
    // "example.com", but not "gimp-2.10" nor "python3.12"
    let is_domain = ending.len() >= 2 && ending.chars().all(|letter| letter.is_ascii_alphabetic());
    if first.contains(':') {
        Some(what.into())
    } else {
        is_domain.then(|| format!("https://{what}"))
    }
}

/// Windows already knows how to open anything.
#[cfg(windows)]
fn opener(what: &str) -> Command {
    let what = what.trim().replace('"', "");
    let is_page =
        what.starts_with("www.") || what.split('/').next().is_some_and(|name| name.ends_with(".com"));
    let page = if is_page { "https://" } else { "" };
    super::scripts::with_line(&format!("start \"\" \"{page}{what}\""))
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use crate::tiles::custom::Shell;

    fn wait(launcher: &mut Launcher) -> Vec<(String, bool)> {
        for _ in 0..100 {
            let finished = launcher.finished();
            if !finished.is_empty() {
                return finished;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        vec![]
    }

    #[test]
    fn how_it_went() {
        let mut launcher = Launcher::default();
        let run = |line: String| Start::Run(Shell { line, variables: vec![], dir: "/".into() });
        for (start, is_good) in [
            (run("exit 0".into()), true),
            (run("exit 3".into()), false),
            (Start::Open("true".into()), true),
            (Start::Open("a-program-that-is-not-there x".into()), false),
        ] {
            launcher.start("a".into(), start);
            assert_eq!(wait(&mut launcher), [("a".to_string(), is_good)]);
            assert!(launcher.open.is_empty() && launcher.finished().is_empty());
        }
    }

    #[test]
    fn what_is_opened() {
        assert_eq!(address("https://a.b/c?d=1").as_deref(), Some("https://a.b/c?d=1"));
        assert_eq!(address("github.com/a b").as_deref(), Some("https://github.com/a b"));
        assert_eq!(address("spotify:").as_deref(), Some("spotify:"));
        for program in ["firefox", "gimp-2.10", "python3.12 a.py", ""] {
            assert_eq!(address(program), None, "{program}");
        }
        let home = opener("~/");
        assert_eq!(home.get_args().count(), 1);
    }
}
