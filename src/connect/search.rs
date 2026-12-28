//! Looks for docks in the network of this PC.
use super::{can_receive, Device};
use crate::discovery::{is_near, read_answer, PORT, QUESTION};
use std::collections::BTreeMap;
use std::io;
use std::net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket};
use std::time::{Duration, Instant};

/// Some networks lose what is sent to everybody.
const TIMES: usize = 3;
const PAUSE: Duration = Duration::from_millis(500);
/// Nothing is sent to it: it only tells which network leads outside.
const OUTSIDE: Ipv4Addr = Ipv4Addr::new(192, 0, 2, 1);

/// The address and the name of each one. `near`: an address of another network to look in.
pub fn search(near: Option<Ipv4Addr>) -> BTreeMap<Ipv4Addr, String> {
    let mut found = BTreeMap::new();
    let Ok(socket) = open() else { return found };
    let targets = [Some(Ipv4Addr::BROADCAST), near.map(everybody_near)];
    for _ in 0..TIMES {
        for target in targets.into_iter().flatten() {
            let _ = socket.send_to(QUESTION, (target, PORT));
        }
        let end = Instant::now() + PAUSE;
        while Instant::now() < end {
            found.extend(receive(&socket));
        }
    }
    found
}

/// The same device, if it now has another address.
pub fn find_again(device: &Device) -> Option<Device> {
    let last: Option<Ipv4Addr> = device.host().parse().ok();
    let others = search(last).into_keys().filter(|&ip| Some(ip) != last);
    others.map(|ip| device.moved_to(ip)).find(can_receive)
}

/// In the network that leads outside: a PC can have others, such as those of virtual machines.
fn open() -> io::Result<UdpSocket> {
    let socket = UdpSocket::bind((local_address().unwrap_or(Ipv4Addr::UNSPECIFIED), 0))?;
    socket.set_broadcast(true)?;
    socket.set_read_timeout(Some(Duration::from_millis(100)))?;
    Ok(socket)
}

fn local_address() -> Option<Ipv4Addr> {
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok()?;
    socket.connect((OUTSIDE, PORT)).ok()?;
    match socket.local_addr().ok()?.ip() {
        IpAddr::V4(address) if is_near(address) => Some(address),
        _ => None,
    }
}

/// In a network of the usual size.
fn everybody_near(address: Ipv4Addr) -> Ipv4Addr {
    let [a, b, c, _] = address.octets();
    Ipv4Addr::new(a, b, c, 255)
}

fn receive(socket: &UdpSocket) -> Option<(Ipv4Addr, String)> {
    let mut data = [0; 128];
    let (size, from) = socket.recv_from(&mut data).ok()?;
    let SocketAddr::V4(from) = from else { return None };
    let name = read_answer(&data[..size])?;
    is_near(*from.ip()).then_some((*from.ip(), name))
}
