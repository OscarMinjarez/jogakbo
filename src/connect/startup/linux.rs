//! In the folder that every desktop reads.
use crate::connect::BACKGROUND;
use std::path::{Path, PathBuf};
use std::{env, fs, io};

pub fn add(program: &Path) -> io::Result<()> {
    let path = path().ok_or(io::ErrorKind::NotFound)?;
    fs::create_dir_all(path.parent().unwrap_or(Path::new("/")))?;
    fs::write(path, entry(program))
}

pub fn remove() -> io::Result<()> {
    match path().map(fs::remove_file) {
        Some(Err(e)) if e.kind() != io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

pub fn is_on() -> bool {
    path().is_some_and(|path| path.exists())
}

fn path() -> Option<PathBuf> {
    let folder = |name: &str| env::var_os(name).filter(|value| !value.is_empty()).map(PathBuf::from);
    let settings = folder("XDG_CONFIG_HOME").or_else(|| Some(folder("HOME")?.join(".config")))?;
    Some(settings.join("autostart/jogakbo.desktop"))
}

fn entry(program: &Path) -> String {
    let mut quoted = String::new();
    for letter in program.to_string_lossy().chars() {
        match letter {
            // once for the quotes, and once more for the file
            '\\' => quoted += r"\\\\",
            '"' | '`' | '$' => quoted.extend([r"\\", &letter.to_string()]),
            '%' => quoted += "%%",
            _ => quoted.push(letter),
        }
    }
    format!("[Desktop Entry]\nType=Application\nName=Jogakbo\nExec=\"{quoted}\" send {BACKGROUND}\nNoDisplay=true\n")
}

#[test]
fn entries() {
    assert!(entry(Path::new("/home/ana maria/jogakbo"))
        .contains("\nExec=\"/home/ana maria/jogakbo\" send --background\n"));
    assert!(entry(Path::new("/a%b$c")).contains(r#""/a%%b\\$c""#));
}
