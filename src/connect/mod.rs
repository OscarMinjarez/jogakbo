//! The dock of another device, seen from the PC: how to find it, enter it and keep it with data
//! without anybody having to do anything.
mod background;
mod remembered;
mod search;
mod ssh;
mod startup;
mod wizard;

pub use background::{auto, keep_sending, Lock, BACKGROUND};
pub use remembered::Device;
pub use search::find_again;
pub use ssh::{can_receive, ssh_to};
pub use wizard::connect;
