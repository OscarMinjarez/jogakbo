//! The programs that use the most memory and CPU. They are only looked at when the dock asks, which
//! it does while somebody sees them there.
use super::processes::{processes, title};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant};

/// CPU is measured between two looks: this long if there was none just before.
const FIRST_WAIT: Duration = Duration::from_millis(500);
const RECENT: Duration = Duration::from_secs(10);
/// How many are sent: those with the most memory and, if they are others, those with the most CPU.
const MOST_MEMORY: usize = 20;
const MOST_CPU: usize = 10;
const BYTES_PER_MB: f64 = 1_048_576.0;

pub struct Process {
    pub id: u32,
    /// Its file, without the folder.
    pub name: String,
    /// Bytes that are only its own.
    pub memory: u64,
    /// Seconds of CPU since it started.
    pub cpu_time: f64,
}

/// Works in its own thread.
pub struct Apps(Sender<()>);

impl Apps {
    /// output receives a line each time that it is asked.
    pub fn start(output: impl FnMut(&str) + Send + 'static) -> Apps {
        let (sender, asked) = channel();
        thread::spawn(move || work(asked, output));
        Apps(sender)
    }

    pub fn ask(&self) {
        let _ = self.0.send(());
    }
}

fn work(asked: Receiver<()>, mut output: impl FnMut(&str)) {
    let cores = thread::available_parallelism().map_or(1, |cores| cores.get()) as f64;
    let mut titles: HashMap<String, String> = HashMap::new();
    let mut before: Option<(Vec<Process>, Instant)> = None;
    while asked.recv().is_ok() {
        let (old, since) = before.take().filter(|(_, at)| at.elapsed() < RECENT).unwrap_or_else(|| {
            let first = (processes(), Instant::now());
            thread::sleep(FIRST_WAIT);
            first
        });
        let now = processes();
        let available = since.elapsed().as_secs_f64() * cores;
        let apps = most_used(group(&now, &old, available));
        let describe = |app: &App| {
            let title = titles.entry(app.name.clone()).or_insert_with(|| title(app.id, &app.name));
            app.describe(title)
        };
        output(&format!("{}\n", json!({"apps": apps.iter().map(describe).collect::<Vec<_>>()})));
        before = Some((now, Instant::now()));
        // several in a row are the same question
        asked.try_iter().for_each(drop);
    }
}

/// All the processes of a program.
#[derive(PartialEq, Debug)]
struct App {
    /// One of them.
    id: u32,
    name: String,
    count: usize,
    memory: u64,
    /// From 0 to 100, of all the cores.
    cpu: f64,
}

impl App {
    fn describe(&self, title: &str) -> Value {
        json!({
            "name": title,
            "count": self.count,
            "mb": (self.memory as f64 / BYTES_PER_MB).round(),
            "cpu": (self.cpu * 10.0).round() / 10.0,
        })
    }
}

/// available: seconds of CPU that there were between both looks.
fn group(now: &[Process], old: &[Process], available: f64) -> Vec<App> {
    let times: HashMap<_, _> = old.iter().map(|old| ((old.id, &*old.name), old.cpu_time)).collect();
    let mut apps: HashMap<String, App> = HashMap::new();
    for process in now {
        // one that was not there has just started: all its time is new
        let before = times.get(&(process.id, &*process.name)).copied().unwrap_or(0.0);
        let cpu = (process.cpu_time - before).max(0.0) / available.max(0.001) * 100.0;
        let app = apps.entry(process.name.to_lowercase()).or_insert_with(|| App {
            id: process.id,
            name: process.name.clone(),
            count: 0,
            memory: 0,
            cpu: 0.0,
        });
        app.count += 1;
        app.memory += process.memory;
        app.cpu = (app.cpu + cpu).min(100.0);
    }
    apps.into_values().collect()
}

fn most_used(mut apps: Vec<App>) -> Vec<App> {
    apps.sort_by(|a, b| b.memory.cmp(&a.memory).then_with(|| a.name.cmp(&b.name)));
    let mut others = apps.split_off(MOST_MEMORY.min(apps.len()));
    others.sort_by(|a, b| b.cpu.total_cmp(&a.cpu));
    apps.extend(others.into_iter().take(MOST_CPU).filter(|app| app.cpu > 0.0));
    apps
}

#[cfg(test)]
mod tests {
    use super::*;

    fn process(id: u32, name: &str, memory: u64, cpu_time: f64) -> Process {
        Process { id, name: name.into(), memory, cpu_time }
    }

    #[test]
    fn the_processes_of_a_program_go_together() {
        let old = [process(1, "a.exe", 5, 10.0), process(2, "a.exe", 5, 3.0), process(3, "b.exe", 9, 7.0)];
        // the number of the last one is now of another program
        let now = [process(1, "a.exe", 6, 11.0), process(2, "A.exe", 7, 3.0), process(3, "c.exe", 9, 0.5)];
        let mut apps = group(&now[..1], &old, 4.0);
        assert_eq!(apps, [App { id: 1, name: "a.exe".into(), count: 1, memory: 6, cpu: 25.0 }]);
        apps = most_used(group(&now, &old, 20.0));
        let seen: Vec<_> = apps.iter().map(|app| (&*app.name, app.count, app.memory)).collect();
        assert_eq!(seen, [("a.exe", 2, 13), ("c.exe", 1, 9)]);
        assert_eq!(apps[1].cpu, 2.5);
    }

    #[test]
    fn a_busy_one_with_little_memory_is_there_too() {
        let app = |i: usize, cpu| App { id: 0, name: format!("{i}"), count: 1, memory: 1000 - i as u64, cpu };
        let mut apps: Vec<App> = (0..50).map(|i| app(i, 0.0)).collect();
        apps[45].cpu = 80.0;
        let apps = most_used(apps);
        assert_eq!((apps.len(), &*apps[0].name, &*apps[20].name), (21, "0", "45"));
    }

    #[test]
    fn this_program_is_found() {
        let id = std::process::id();
        let all = processes();
        let own = all.iter().find(|process| process.id == id).unwrap();
        assert!(own.memory > 100_000 && own.name.contains("jogakbo"), "{} {}", own.memory, own.name);
        assert!(own.cpu_time >= 0.0 && !title(id, &own.name).is_empty());
    }
}
