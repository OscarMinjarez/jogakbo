//! Every process, from /proc.
use crate::computer::apps::Process;
use std::fs;
use std::path::Path;

pub fn processes() -> Vec<Process> {
    let (page, ticks) = unsafe { (libc::sysconf(libc::_SC_PAGESIZE), libc::sysconf(libc::_SC_CLK_TCK)) };
    let Ok(folders) = fs::read_dir("/proc") else { return vec![] };
    let read = |folder: fs::DirEntry| {
        let id = folder.file_name().to_str()?.parse().ok()?;
        let read = |name| fs::read_to_string(folder.path().join(name)).ok();
        let (name, time) = parse_stat(&read("stat")?)?;
        let memory = own_pages(&read("statm")?)? * page.max(1) as u64;
        // those of the system itself have no memory
        (memory > 0).then(|| Process {
            id,
            name: file_name(&folder.path()).unwrap_or(name),
            memory,
            cpu_time: time as f64 / ticks.max(1) as f64,
        })
    };
    folders.flatten().filter_map(read).collect()
}

/// The programs of the desktop have no better name at hand.
pub fn title(_: u32, name: &str) -> String {
    name.into()
}

/// Only for the processes of the same person. The name in "stat" can be that of a thread.
fn file_name(folder: &Path) -> Option<String> {
    let path = fs::read_link(folder.join("exe")).ok()?;
    let name = path.file_name()?.to_str()?;
    // after an update, while the old one is still open
    Some(name.strip_suffix(" (deleted)").unwrap_or(name).into())
}

/// "id (name) state parent ...": the name, which can have anything inside, and the time of CPU.
fn parse_stat(stat: &str) -> Option<(String, u64)> {
    const USER_TIME: usize = 11;
    let (start, rest) = stat.rsplit_once(')')?;
    let name = start.split_once('(')?.1;
    let numbers: Vec<&str> = rest.split_whitespace().collect();
    let number = |i: usize| numbers.get(i)?.parse::<u64>().ok();
    Some((name.into(), number(USER_TIME)? + number(USER_TIME + 1)?))
}

/// "size resident shared ...", without what is shared with others.
fn own_pages(statm: &str) -> Option<u64> {
    let mut numbers = statm.split_whitespace().skip(1).map(|number| number.parse::<u64>().ok());
    Some(numbers.next()??.saturating_sub(numbers.next()??))
}

#[test]
fn reading_proc() {
    let stat = "42 (a) b (c) S 1 2 3 4 5 6 7 8 9 10 250 50 0 0 20 0 1 0 99";
    assert_eq!(parse_stat(stat), Some(("a) b (c".into(), 300)));
    assert_eq!(parse_stat("42 (a) S 1"), None);
    assert_eq!((own_pages("900 500 200 1 0 300 0\n"), own_pages("9")), (Some(300), None));
}
