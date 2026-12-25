//! CPU and memory in use, from /proc.
use super::feeder::Output;
use crate::platform::utc_offset;
use crate::tiles::seconds;
use serde_json::{json, Value};
use std::time::{Duration, SystemTime};
use std::{fs, thread};

const PERIOD: Duration = Duration::from_secs(2);
/// /proc/meminfo counts in kB.
const KB_PER_GB: f64 = 1_048_576.0;

pub fn work(output: Output) {
    let read = |path| fs::read_to_string(path).unwrap_or_default();
    let mut last = Times::default();
    loop {
        let times = Times::parse(&read("/proc/stat")).unwrap_or(last);
        let cpu = times.usage_since(last);
        last = times;
        if let Some(memory) = memory(&read("/proc/meminfo")) {
            if !output.send(&describe(cpu, memory)) {
                return;
            }
        }
        thread::sleep(PERIOD);
    }
}

fn describe(cpu: f64, (used, total): (f64, f64)) -> Value {
    let round = |number: f64| (number * 10.0).round() / 10.0;
    let minutes = utc_offset(seconds(SystemTime::now())) / 60;
    json!({"pc": {"cpu": round(cpu), "used": round(used), "total": round(total), "utc": minutes}})
}

/// Since it was turned on.
#[derive(Clone, Copy, Default)]
struct Times {
    idle: u64,
    total: u64,
}

impl Times {
    /// "cpu  user nice system idle iowait irq softirq steal guest guest_nice"
    fn parse(stat: &str) -> Option<Times> {
        let numbers = stat.lines().next()?.strip_prefix("cpu ")?.split_whitespace();
        // the time of the guests is already in the first ones
        let numbers: Vec<u64> = numbers.take(8).filter_map(|number| number.parse().ok()).collect();
        Some(Times { idle: numbers.get(3)? + numbers.get(4)?, total: numbers.iter().sum() })
    }

    /// From 0 to 100.
    fn usage_since(self, last: Times) -> f64 {
        let total = self.total.saturating_sub(last.total);
        let idle = self.idle.saturating_sub(last.idle);
        if total == 0 {
            return 0.0;
        }
        100.0 * (1.0 - idle as f64 / total as f64).clamp(0.0, 1.0)
    }
}

/// Used and total, in GB. What Linux keeps only in case it is needed again is not in use.
fn memory(info: &str) -> Option<(f64, f64)> {
    let number = |name: &str| -> Option<f64> {
        let line = info.lines().find_map(|line| line.strip_prefix(name)?.strip_prefix(':'))?;
        Some(line.split_whitespace().next()?.parse::<f64>().ok()? / KB_PER_GB)
    };
    let total = number("MemTotal")?;
    Some((total - number("MemAvailable")?, total))
}

#[test]
fn cpu_and_memory() {
    let before = Times::parse("cpu  100 0 100 700 100 0 0 0 50 0\ncpu0 1 1").unwrap();
    let after = Times::parse("cpu  140 0 110 740 110 0 0 0 90 0\n").unwrap();
    assert_eq!(after.usage_since(before), 50.0);
    assert_eq!(after.usage_since(after), 0.0);
    let info = "MemTotal:       16777216 kB\nMemFree:  1 kB\nMemAvailable:   12582912 kB\n";
    assert_eq!(memory(info), Some((4.0, 16.0)));
    assert_eq!(memory(""), None);
}
