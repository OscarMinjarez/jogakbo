//! Runs the scripts of the tiles and leaves what they write where the dock reads it.
//!
//! So that they never weigh: only those of the tiles that are seen, never the same one twice at
//! once, and none for longer than TIMEOUT or writing more than MAX_OUTPUT.
use crate::lang::{fill, tr};
use crate::tiles::custom::{result_file, Job, Shell};
use serde_json::json;
use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};
use std::{fs, io};

const TIMEOUT: Duration = Duration::from_secs(10);
const MAX_OUTPUT: u64 = 16 * 1024;
const PAUSE: Duration = Duration::from_millis(500);
const PAUSE_WHILE_RUNNING: Duration = Duration::from_millis(100);

/// They end when this is dropped.
pub struct Scripts {
    run: PathBuf,
    jobs: Vec<Job>,
    shared: Arc<Shared>,
    /// None until there is a script.
    thread: Option<JoinHandle<()>>,
}

#[derive(Default)]
struct Shared {
    jobs: Mutex<Vec<Job>>,
    is_over: AtomicBool,
}

struct Running {
    name: String,
    child: Child,
    output: Receiver<Vec<u8>>,
    written: Option<Vec<u8>>,
    start: Instant,
}

impl Scripts {
    pub fn new(run: &Path) -> Scripts {
        Scripts { run: run.into(), jobs: vec![], shared: Arc::default(), thread: None }
    }

    /// The ones that have to be running from now on.
    pub fn set(&mut self, jobs: Vec<Job>) {
        if jobs == self.jobs {
            return;
        }
        self.jobs = jobs.clone();
        *self.shared.jobs.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = jobs;
        match &self.thread {
            Some(thread) => thread.thread().unpark(),
            None => {
                let (shared, run) = (self.shared.clone(), self.run.clone());
                self.thread = Some(thread::spawn(move || attend(&shared, &run)));
            }
        }
    }
}

impl Drop for Scripts {
    fn drop(&mut self) {
        self.shared.is_over.store(true, Ordering::Relaxed);
        if let Some(thread) = self.thread.take() {
            thread.thread().unpark();
            let _ = thread.join();
        }
    }
}

fn attend(shared: &Shared, run: &Path) {
    let mut running: Vec<Running> = vec![];
    // how each one was the last time it ran, and when
    let mut last: HashMap<String, (Job, Instant)> = HashMap::new();
    while !shared.is_over.load(Ordering::Relaxed) {
        let jobs = shared.jobs.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).clone();
        last.retain(|name, _| jobs.iter().any(|job| job.name == *name));
        running.retain_mut(|script| match script.finish() {
            Some(result) => {
                write_result(run, &script.name, &result);
                false
            }
            None => true,
        });
        for job in jobs {
            let every = Duration::from_secs(job.every);
            let is_recent =
                last.get(&job.name).is_some_and(|(before, time)| *before == job && time.elapsed() < every);
            if is_recent || running.iter().any(|script| script.name == job.name) {
                continue;
            }
            match Running::start(&job) {
                Ok(script) => running.push(script),
                Err(e) => write_result(run, &job.name, &error(&e.to_string())),
            }
            last.insert(job.name.clone(), (job, Instant::now()));
        }
        thread::park_timeout(if running.is_empty() { PAUSE } else { PAUSE_WHILE_RUNNING });
    }
    for mut script in running {
        script.kill();
    }
}

impl Running {
    fn start(job: &Job) -> io::Result<Running> {
        let mut command = shell(&job.shell);
        command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null());
        let mut child = command.spawn()?;
        let (sender, output) = channel();
        if let Some(stdout) = child.stdout.take() {
            thread::spawn(move || {
                let mut written = vec![];
                let _ = stdout.take(MAX_OUTPUT).read_to_end(&mut written);
                let _ = sender.send(written);
            });
        }
        Ok(Running { name: job.name.clone(), child, output, written: None, start: Instant::now() })
    }

    /// What it wrote, or what went wrong. None if it is still running.
    fn finish(&mut self) -> Option<Vec<u8>> {
        if self.written.is_none() {
            self.written = self.output.try_recv().ok();
        }
        if self.written.is_some() {
            if let Ok(Some(status)) = self.child.try_wait() {
                let code = status.code().unwrap_or(-1);
                let failure = || error(&fill("Failed: code {}", &[&code]));
                return if status.success() { self.written.take() } else { Some(failure()) };
            }
        }
        if self.start.elapsed() < TIMEOUT {
            return None;
        }
        self.kill();
        Some(error(tr("Took too long")))
    }

    /// With everything it started.
    fn kill(&mut self) {
        #[cfg(unix)]
        unsafe {
            libc::killpg(self.child.id() as libc::pid_t, libc::SIGKILL);
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// A command as the shell of the system starts it.
pub fn shell(shell: &Shell) -> Command {
    let mut command = with_line(&shell.line);
    command.envs(shell.variables.iter().map(|(name, value)| (name, value)));
    if shell.dir.is_dir() {
        command.current_dir(&shell.dir);
    }
    command
}

#[cfg(unix)]
pub fn with_line(line: &str) -> Command {
    let mut command = Command::new("sh");
    command.args(["-c", line]);
    std::os::unix::process::CommandExt::process_group(&mut command, 0);
    command
}

#[cfg(windows)]
pub fn with_line(line: &str) -> Command {
    use std::os::windows::process::CommandExt;
    let mut command = Command::new("cmd");
    // as it was written: cmd does not understand the usual quotes around everything
    command.raw_arg("/D /S /C \"").raw_arg(line).raw_arg("\"").creation_flags(super::NO_WINDOW);
    command
}

fn error(text: &str) -> Vec<u8> {
    json!({ "error": text }).to_string().into_bytes()
}

/// All at once, so that the dock never reads half of it.
fn write_result(run: &Path, name: &str, result: &[u8]) {
    let path = run.join(result_file(name));
    let new = run.join(result_file(name) + ".new");
    let _ = fs::write(&new, result).and_then(|_| fs::rename(new, path));
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    fn job(dir: &Path, name: &str, line: &str) -> Job {
        let variables = vec![("city".into(), "a; b".into())];
        let shell = Shell { line: line.into(), variables, dir: dir.into() };
        Job { name: name.into(), shell, every: 3600, asked: 0 }
    }

    fn wait_for(path: &Path) -> String {
        for _ in 0..100 {
            if let Ok(text) = fs::read_to_string(path) {
                return text;
            }
            thread::sleep(Duration::from_millis(50));
        }
        panic!("{}", path.display());
    }

    #[test]
    fn running_scripts() {
        let dir = std::env::temp_dir().join(format!("jogakbo-scripts-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let result = |name: &str| dir.join(result_file(name));
        let mut scripts = Scripts::new(&dir);
        let job = |name, line| job(&dir, name, line);
        let ok = job("ok", "pwd; echo x >> times; echo \"$city\" > city");
        scripts.set(vec![ok.clone(), job("bad", "echo a; exit 3"), job("endless", "yes")]);
        assert!(wait_for(&result("ok")).trim_end().ends_with(dir.file_name().unwrap().to_str().unwrap()));
        assert_eq!(fs::read_to_string(dir.join("city")).unwrap(), "a; b\n");
        assert!(wait_for(&result("bad")).contains('3'));

        // a touch runs it again before its time
        scripts.set(vec![Job { asked: 1, ..ok }, job("slow", "sleep 60 & echo $! > pid; wait")]);
        let pid = loop {
            let pid = wait_for(&dir.join("pid"));
            if !pid.is_empty() {
                break pid;
            }
        };
        thread::sleep(Duration::from_millis(700));
        assert_eq!(fs::read_to_string(dir.join("times")).unwrap().lines().count(), 2);

        // nothing is left behind, not even what a script started
        let start = Instant::now();
        drop(scripts);
        assert!(start.elapsed() < Duration::from_secs(3));
        thread::sleep(Duration::from_millis(200));
        let alive = Command::new("ps").args(["-o", "stat=", "-p", pid.trim()]).output().unwrap().stdout;
        assert!(alive.is_empty() || alive.starts_with(b"Z"), "{alive:?}");
        fs::remove_dir_all(&dir).unwrap();
    }
}
