//! connect: finds a dock, lets this PC enter it, and leaves it receiving the data for good.
use super::background::{stop, turn_on};
use super::search::search;
use super::ssh::{can_enter, openssh};
use super::{can_receive, Device};
use crate::lang::{fill, tr};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::{env, fs};

const KEYS: [&str; 3] = ["id_ed25519", "id_ecdsa", "id_rsa"];
/// The first one whose docks answer.
const FIRST_VERSION: &str = "0.8.1";
const ADD_KEY: &str = "umask 077; mkdir -p ~/.ssh && cat >> ~/.ssh/authorized_keys";

/// address: user@ip, to not look for it.
pub fn connect(address: Option<&str>) -> Result<(), String> {
    let device = match address {
        Some(address) => Device::new(address).ok_or("jogakbo connect user@ip")?,
        None => find()?,
    };
    if !can_enter(&device) {
        allow_this_pc(&device)?;
    }
    if !can_receive(&device) {
        return Err(fill("{} cannot give data to the dock. In that device: ", &[&device.user()])
            + &format!("sudo sh /opt/jogakbo/configure.sh {}", device.user()));
    }
    stop()?;
    device.save().map_err(|e| e.to_string())?;
    turn_on()?;
    println!("{}", fill("Connected: {}", &[&device.address]));
    println!("{}", tr("From now on the data is sent by itself, also when the PC starts."));
    println!("{}", tr("To stop it: jogakbo auto off"));
    Ok(())
}

fn find() -> Result<Device, String> {
    println!("{}", tr("Looking for docks in your network..."));
    let known = Device::load();
    let last = known.as_ref().and_then(|device| device.host().parse().ok());
    let found: Vec<_> = search(last).into_iter().collect();
    let position = match found.len() {
        0 => return Err(fill(
            "No dock answers. It must be on, in the same network, with version {} or later. If you know its address: jogakbo connect user@ip",
            &[&FIRST_VERSION],
        )),
        1 => 0,
        _ => choose(&found.iter().map(|(ip, name)| format!("{name} ({ip})")).collect::<Vec<_>>())?,
    };
    let (ip, name) = &found[position];
    println!("{}", fill("Found: {}", &[&format!("{name} ({ip})")]));

    // the one of the last time needs no questions
    if let Some(known) = known {
        let same = if known.host() == ip.to_string() { known } else { known.moved_to(*ip) };
        if can_receive(&same) {
            return Ok(same);
        }
    }
    let user = ask(&fill("User of {}: ", &[name]))?;
    Device::new(&format!("{user}@{ip}")).ok_or_else(|| tr("That is not a user name").into())
}

fn choose(names: &[String]) -> Result<usize, String> {
    for (i, name) in names.iter().enumerate() {
        println!("  {}. {name}", i + 1);
    }
    loop {
        let answer: Option<usize> = ask(tr("Number: "))?.parse().ok();
        if let Some(number) = answer.filter(|number| (1..=names.len()).contains(number)) {
            return Ok(number - 1);
        }
    }
}

/// An error if there is nobody to answer.
fn ask(question: &str) -> Result<String, String> {
    print!("{question}");
    let _ = io::stdout().flush();
    let mut answer = String::new();
    let size = io::stdin().read_line(&mut answer).map_err(|e| e.to_string())?;
    if size == 0 {
        return Err(tr("Cancelled").into());
    }
    Ok(answer.trim().to_string())
}

/// ssh asks for the password in the terminal, only this time. It never goes through here.
fn allow_this_pc(device: &Device) -> Result<(), String> {
    let key = public_key()?;
    println!("{}", fill("Password of {}, only this time:", &[&device.address]));
    let failed = || tr("The device did not let this PC in").to_string();
    let mut ssh = openssh("ssh")
        .args(["-T", "-oConnectTimeout=10", "-oStrictHostKeyChecking=accept-new", &device.address, ADD_KEY])
        .stdin(Stdio::piped())
        .spawn()
        .map_err(|e| format!("ssh: {e}"))?;
    if let Some(mut input) = ssh.stdin.take() {
        let _ = writeln!(input, "{}", key.trim());
    }
    let is_added = ssh.wait().is_ok_and(|status| status.success());
    if is_added && can_enter(device) {
        Ok(())
    } else {
        Err(failed())
    }
}

/// The one of the user, or a new one.
fn public_key() -> Result<String, String> {
    let folder = home().join(".ssh");
    let read = |name: &&str| fs::read_to_string(folder.join(name).with_extension("pub")).ok();
    if let Some(key) = KEYS.iter().filter(|name| folder.join(name).exists()).find_map(read) {
        return Ok(key);
    }
    let path = folder.join(KEYS[0]);
    if path.exists() {
        return Err(fill("Missing: {}", &[&path.with_extension("pub").display()]));
    }
    create_key(&path).map_err(|e| format!("ssh-keygen: {e}"))?;
    fs::read_to_string(path.with_extension("pub")).map_err(|e| e.to_string())
}

fn create_key(path: &Path) -> io::Result<()> {
    let mut folder = fs::DirBuilder::new();
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut folder, 0o700);
    folder.recursive(true).create(path.parent().unwrap_or(Path::new(".")))?;
    let mut keygen = openssh("ssh-keygen");
    keygen.args(["-q", "-t", "ed25519", "-N", "", "-f"]).arg(path);
    if keygen.stdin(Stdio::null()).status()?.success() {
        Ok(())
    } else {
        Err(io::ErrorKind::Other.into())
    }
}

fn home() -> PathBuf {
    env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map_or_else(PathBuf::new, PathBuf::from)
}
