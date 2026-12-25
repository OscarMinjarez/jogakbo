//! Reads music, weather, messages and usage, each one in its own thread: none waits for another.
use super::{forecast, notices, players, usage};
use std::io::{pipe, PipeReader, PipeWriter, Write};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::thread;

/// Its threads end when nobody reads what they write.
pub struct Feeder;

impl Feeder {
    /// Its output has one line of JSON for each thing.
    pub fn start(_: &Path) -> Option<(Feeder, PipeReader)> {
        let (reader, writer) = pipe().ok()?;
        let output = Output(Arc::new(Mutex::new(writer)));
        for work in [players::work, notices::work, usage::work, forecast::work] {
            let output = output.clone();
            thread::spawn(move || work(output));
        }
        Some((Feeder, reader))
    }

    pub fn is_running(&mut self) -> bool {
        true
    }
}

/// Whole lines, even if several threads write at the same time.
#[derive(Clone)]
pub struct Output(Arc<Mutex<PipeWriter>>);

impl Output {
    /// False if nobody reads any more.
    pub fn send(&self, line: &serde_json::Value) -> bool {
        self.0.lock().is_ok_and(|mut writer| writer.write_all(format!("{line}\n").as_bytes()).is_ok())
    }
}
