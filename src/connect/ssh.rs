//! The commands that enter the device.
use super::Device;
use std::process::{Command, Stdio};

const OPTIONS: [&str; 5] =
    ["-T", "-oBatchMode=yes", "-oConnectTimeout=5", "-oServerAliveInterval=10", "-oServerAliveCountMax=2"];
/// The dock is installed, and this user can give it data.
const CHECK: &str = "test -x /opt/jogakbo/feed-in && test -w /run/jogakbo";

/// One of the programs of OpenSSH, without a window of its own.
pub fn openssh(name: &str) -> Command {
    #[cfg(windows)]
    {
        let system = std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into());
        let folder = std::path::Path::new(&system).join(r"System32\OpenSSH");
        Command::new(folder.join(name).with_extension("exe"))
    }
    #[cfg(not(windows))]
    Command::new(name)
}

/// Runs something in the device, only if it can be done without asking anything.
pub fn ssh_to(device: &Device, command: &str) -> Command {
    let mut ssh = openssh("ssh");
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut ssh, crate::computer::NO_WINDOW);
    ssh.args(OPTIONS);
    if let Some(key) = &device.key {
        // it was found in the network: it only gets data if it proves to be the same one
        ssh.args(["-oStrictHostKeyChecking=yes".into(), format!("-oHostKeyAlias={key}")]);
    }
    ssh.args([&device.address, command]);
    ssh
}

/// False if it is another device: its key would not be the known one.
pub fn can_receive(device: &Device) -> bool {
    succeeds(ssh_to(device, CHECK))
}

/// Whether this PC enters by itself, even if there is no dock.
pub fn can_enter(device: &Device) -> bool {
    succeeds(ssh_to(device, "true"))
}

fn succeeds(mut command: Command) -> bool {
    command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    command.status().is_ok_and(|status| status.success())
}
