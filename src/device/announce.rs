//! Answers the PCs that look for docks in the network.
use crate::discovery::{answer, is_near, PORT, QUESTION};
use std::net::{IpAddr, Ipv4Addr, UdpSocket};
use std::time::Duration;
use std::{fs, thread};

const RETRY: Duration = Duration::from_secs(5);

/// In its own thread: without network there is still a dock.
pub fn start() {
    thread::spawn(|| match UdpSocket::bind((Ipv4Addr::UNSPECIFIED, PORT)) {
        Ok(socket) => answer_everybody(&socket),
        Err(e) => eprintln!("{PORT}/udp: {e}"),
    });
}

fn answer_everybody(socket: &UdpSocket) {
    // one more, to tell the question from something longer
    let mut data = [0; QUESTION.len() + 1];
    loop {
        match socket.recv_from(&mut data) {
            Ok((size, from)) => {
                let is_from_near = matches!(from.ip(), IpAddr::V4(address) if is_near(address));
                if is_from_near && &data[..size] == QUESTION {
                    let _ = socket.send_to(answer(&name()).as_bytes(), from);
                }
            }
            Err(_) => thread::sleep(RETRY),
        }
    }
}

fn name() -> String {
    fs::read_to_string("/proc/sys/kernel/hostname").unwrap_or_else(|_| "dock".into())
}
