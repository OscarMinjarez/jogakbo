//! The dock of this same computer, in a terminal: no tablet and no SSH.
use crate::{dock::Dock, draw::Px, mirror::Source, screen::{Conf, Grid}, tiles::seconds};
use std::{fs, path::{Path, PathBuf}, time::SystemTime};

/// Folder of the user for the data of the dock. claude-hook.sh looks for it too.
fn base() -> PathBuf {
    let var = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    if cfg!(windows) { var("LOCALAPPDATA").unwrap_or_else(std::env::temp_dir).join("jogakbo") }
    else { var("HOME").unwrap_or_else(std::env::temp_dir).join(".local/state/jogakbo") }
}
/// Where data arrives: the folder of the service if it is installed, otherwise the one of the user.
pub fn run_dir() -> PathBuf {
    let service = Path::new(crate::RUN);
    if cfg!(target_os = "linux") && service.is_dir() { service.into() } else { base().join("run") }
}
/// jogakbo.conf of the user, or the one of the whole system.
pub fn conf_text() -> String {
    fs::read_to_string(base().join("jogakbo.conf")).or_else(|_| fs::read_to_string("/etc/jogakbo.conf")).unwrap_or_default()
}

/// The largest canvas: 7x4 tiles.
const MAX: (usize, usize) = (1280, 800);

/// Draws the dock in memory, as big as the terminal allows.
pub struct Local { run: PathBuf, c: Conf, dock: Option<Dock>, fresh: bool, _feeder: Option<feeder::Feeder>, _mark: Mark }
impl Local {
    pub fn open() -> Result<Local, String> {
        let run = run_dir(); let e = |e: std::io::Error| format!("{}: {e}", run.display());
        if run != Path::new(crate::RUN) {
            let mut b = fs::DirBuilder::new(); b.recursive(true);
            #[cfg(unix)] std::os::unix::fs::DirBuilderExt::mode(&mut b, 0o700);
            b.create(&run).map_err(e)?;
            for f in [".music", ".weather", ".messages", ".pc"] { let _ = fs::remove_file(run.join(f)); } // from the last time
        }
        let mark = Mark::new(&base());
        Ok(Local { c: Conf::load(), dock: None, fresh: false, _feeder: feeder::Feeder::start(&base(), &run), _mark: mark, run })
    }
}
impl Source for Local {
    fn grid(&mut self, (cols, rows): (usize, usize), (cw, ch): (usize, usize)) -> Option<Grid> {
        let (w, h) = ((cols * cw).min(MAX.0), (rows.saturating_sub(1) * ch).saturating_sub(5).min(MAX.1)); // 5: what the mirror may add on top
        let m = Grid::new(w, h);
        if m.cols == 0 || m.rows == 0 { self.dock = None; return None; }
        if self.dock.as_ref().map(|d| d.m) != Some(m) { self.dock = Some(Dock::new(&self.run, w, h, None, &self.c)); self.fresh = true; }
        Some(m)
    }
    fn load(&mut self) -> Option<(Vec<Px>, bool)> {
        let d = self.dock.as_mut()?; d.step(seconds(SystemTime::now())).ok()?;
        Some((d.l.px.clone(), std::mem::take(&mut self.fresh)))
    }
}

/// While the dock is open, a file says where the program is, so the Claude Code hook can call it.
struct Mark(PathBuf);
impl Mark {
    fn new(base: &Path) -> Mark {
        let p = base.join("exe");
        if let Ok(e) = std::env::current_exe() { let _ = fs::create_dir_all(base).and_then(|_| fs::write(&p, format!("{}\n", e.display().to_string().replace('\\', "/")))); }
        Mark(p)
    }
}
impl Drop for Mark { fn drop(&mut self) { let _ = fs::remove_file(&self.0); } }

/// Reads music, weather, messages and usage from this computer.
#[cfg(windows)]
mod feeder {
    use std::{fs, os::windows::process::CommandExt, path::Path, process::{Child, Command, Stdio}};
    pub struct Feeder(Child);
    impl Feeder {
        pub fn start(base: &Path, run: &Path) -> Option<Feeder> {
            let script = base.join("sender.ps1"); fs::write(&script, include_str!("../scripts/sender.ps1")).ok()?;
            let shell = Path::new(&std::env::var_os("SystemRoot")?).join(r"System32\WindowsPowerShell\v1.0\powershell.exe");
            let mut c = Command::new(shell).args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-File"]).arg(&script).args(["-Stdout", "-Owner", &std::process::id().to_string()])
                .stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).creation_flags(0x0800_0000).spawn().ok()?; // no window
            let (out, run) = (c.stdout.take()?, run.to_path_buf());
            std::thread::spawn(move || crate::input::feed_from(out, &run, || true));
            Some(Feeder(c))
        }
    }
    impl Drop for Feeder { fn drop(&mut self) { let _ = self.0.kill(); let _ = self.0.wait(); } }
}
/// Other systems have no reader yet: only what arrives by other means is shown.
#[cfg(not(windows))]
mod feeder {
    pub struct Feeder;
    impl Feeder { pub fn start(_: &std::path::Path, _: &std::path::Path) -> Option<Feeder> { None } }
}
