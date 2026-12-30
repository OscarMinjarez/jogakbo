//! What a Linux desktop knows, gathered from its own services: the players and the notifications
//! through D-Bus, the sound with pactl, and the usage from /proc.
mod cover;
mod dbus;
pub mod feeder;
mod forecast;
mod meter;
mod microphone;
pub mod mixer;
mod notices;
pub mod open;
mod pactl;
pub mod players;
pub mod processes;
mod usage;
