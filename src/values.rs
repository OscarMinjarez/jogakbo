//! The files that the person can write: tiles, plugins and themes. Each one has "name = value"
//! lines. Comments only go in lines of their own, because a command or a color can have a #.
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::{fs, io};

const EXTENSION: &str = "conf";
const MAX_NAME: usize = 32;

#[derive(Clone, Default, PartialEq, Debug)]
pub struct Values(BTreeMap<String, String>);

impl Values {
    pub fn parse(text: &str) -> Values {
        let pairs = text.lines().filter_map(split_line);
        Values(pairs.map(|(name, value)| (name.into(), value.into())).collect())
    }

    /// None if it is missing or empty.
    pub fn get(&self, name: &str) -> Option<&str> {
        self.0.get(name).map(String::as_str).filter(|value| !value.is_empty())
    }

    pub fn has(&self, name: &str) -> bool {
        self.0.contains_key(name)
    }

    pub fn set(&mut self, name: &str, value: &str) {
        self.0.insert(name.into(), value.into());
    }

    pub fn remove(&mut self, name: &str) {
        self.0.remove(name);
    }

    /// The same text with these values: the rest of its lines stay as they are.
    fn write_over(&self, text: &str) -> String {
        let mut lines: Vec<String> = text.lines().map(String::from).collect();
        for (name, value) in &self.0 {
            let old = lines.iter().rposition(|line| split_line(line).is_some_and(|(other, _)| other == name));
            let line = format!("{name} = {value}");
            match old {
                Some(i) => lines[i] = line,
                None => lines.push(line),
            }
        }
        lines.join("\n") + "\n"
    }
}

fn split_line(line: &str) -> Option<(&str, &str)> {
    let (name, value) = line.split_once('=').filter(|_| !line.trim_start().starts_with('#'))?;
    Some((name.trim(), value.trim()))
}

/// Several files of the same kind. The name of each one is that of its file.
#[derive(Clone)]
pub struct Folder(PathBuf);

impl Folder {
    pub fn new(path: PathBuf) -> Folder {
        Folder(path)
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    fn file(&self, name: &str) -> PathBuf {
        self.0.join(name).with_extension(EXTENSION)
    }

    /// By name.
    pub fn load_all(&self) -> Vec<(String, Values)> {
        let paths = fs::read_dir(&self.0).into_iter().flatten().flatten().map(|entry| entry.path());
        let named = paths.filter(|path| path.extension().is_some_and(|extension| extension == EXTENSION));
        let mut all: Vec<(String, Values)> = named
            .filter_map(|path| {
                let name = path.file_stem()?.to_str().filter(|name| is_valid(name))?;
                Some((name.to_string(), Values::parse(&fs::read_to_string(&path).ok()?)))
            })
            .collect();
        all.sort_by(|a, b| a.0.cmp(&b.0));
        all
    }

    pub fn load(&self, name: &str) -> Option<Values> {
        let is_known = is_valid(name);
        is_known.then(|| fs::read_to_string(self.file(name)).ok())?.map(|text| Values::parse(&text))
    }

    /// If it already exists, its comments stay.
    pub fn save(&self, name: &str, values: &Values) -> io::Result<()> {
        fs::create_dir_all(&self.0)?;
        let path = self.file(name);
        let text = values.write_over(&fs::read_to_string(&path).unwrap_or_default());
        let new = path.with_extension("new");
        fs::write(&new, text)?;
        fs::rename(new, path)
    }

    pub fn delete(&self, name: &str) -> io::Result<()> {
        fs::remove_file(self.file(name))
    }

    /// "clock", or "clock-2" if there is one already.
    pub fn free_name(&self, kind: &str) -> String {
        let names = std::iter::once(kind.to_string()).chain((2..).map(|i| format!("{kind}-{i}")));
        names.into_iter().find(|name| !self.file(name).exists()).unwrap_or_default()
    }
}

/// It is also a name in jogakbo.conf, where capital letters do not count.
pub fn is_valid(name: &str) -> bool {
    let is_known = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_';
    (1..=MAX_NAME).contains(&name.len()) && name.chars().all(is_known)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saving_keeps_the_rest() {
        let mut values = Values::parse("a = 1\nb = x --tag '#1' y=2\n# c = 3");
        assert_eq!((values.get("b"), values.get("c")), (Some("x --tag '#1' y=2"), None));
        values.set("a", "2");
        let text = values.write_over("# mine\na = 1\nother = 1\n");
        assert_eq!(text, "# mine\na = 2\nother = 1\nb = x --tag '#1' y=2\n");
    }

    #[test]
    fn names() {
        assert!(is_valid("disk-2") && !is_valid("") && !is_valid("../x") && !is_valid("Disk"));
    }
}
