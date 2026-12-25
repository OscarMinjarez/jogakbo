//! Uses the programs of the system to download, instead of carrying our own.
use std::env;
use std::path::PathBuf;
use std::process::{Command, Stdio};

/// How this program introduces itself.
const AGENT: &str = "jogakbo";
const CURL_OPTIONS: [&str; 7] = ["-fsSL", "--max-time", "30", "--proto-redir", "=https", "-A", AGENT];

/// A small text; None if it cannot be downloaded.
pub fn text(url: &str) -> Option<String> {
    String::from_utf8(bytes(url)?).ok()
}

/// The same with something that is not text.
pub fn bytes(url: &str) -> Option<Vec<u8>> {
    downloaders().into_iter().find_map(|(program, options)| {
        let mut command = Command::new(program);
        command.args(options).arg(url).stdin(Stdio::null()).stderr(Stdio::null());
        #[cfg(windows)]
        std::os::windows::process::CommandExt::creation_flags(&mut command, crate::computer::NO_WINDOW);
        command.output().ok().filter(|output| output.status.success()).map(|output| output.stdout)
    })
}

/// For an address: everything but plain letters and digits becomes %XX.
pub fn encode(text: &str) -> String {
    let encode_byte = |byte: u8| match byte {
        b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' => char::from(byte).to_string(),
        _ => format!("%{byte:02X}"),
    };
    text.bytes().map(encode_byte).collect()
}

/// Programs that write to their output what they download, in order of preference.
#[cfg(unix)]
fn downloaders() -> Vec<(PathBuf, Vec<&'static str>)> {
    vec![
        ("curl".into(), CURL_OPTIONS.to_vec()),
        ("wget".into(), vec!["-q", "-T", "30", "-U", AGENT, "-O", "-"]),
    ]
}

#[cfg(windows)]
fn downloaders() -> Vec<(PathBuf, Vec<&'static str>)> {
    vec![(system_file("curl.exe"), CURL_OPTIONS.to_vec())]
}

#[cfg(windows)]
fn system_file(name: &str) -> PathBuf {
    PathBuf::from(env::var_os("SystemRoot").unwrap_or_default()).join("System32").join(name)
}

/// The same installer as the first time, for the folder where this program is.
pub fn run_installer(repository: &str) -> Result<bool, String> {
    let error = |e: std::io::Error| e.to_string();
    let program = env::current_exe().and_then(|path| path.canonicalize()).map_err(error)?;
    let folder = program.parent().ok_or("?")?;
    let mut installer = installer().map_err(error)?;
    installer.env("JOGAKBO_URL", repository).env("JOGAKBO_DIR", plain(folder)).env("JOGAKBO_UPDATE", "1");
    Ok(installer.status().map_err(error)?.success())
}

#[cfg(unix)]
fn installer() -> std::io::Result<Command> {
    let mut command = Command::new("sh");
    command.args(["-c", include_str!("../../install.sh")]);
    Ok(command)
}

#[cfg(windows)]
fn installer() -> std::io::Result<Command> {
    let script = crate::computer::user_dir().join("install.ps1");
    std::fs::create_dir_all(crate::computer::user_dir())?;
    std::fs::write(&script, include_str!("../../install.ps1"))?;
    let mut command = Command::new(system_file(r"WindowsPowerShell\v1.0\powershell.exe"));
    command.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"]).arg(script);
    Ok(command)
}

/// Windows adds a prefix to the full paths that some programs do not understand.
fn plain(path: &std::path::Path) -> String {
    let text = path.display().to_string();
    text.strip_prefix(r"\\?\").unwrap_or(&text).to_string()
}

#[test]
fn addresses() {
    assert_eq!(encode("Más & más?"), "M%C3%A1s%20%26%20m%C3%A1s%3F");
}
