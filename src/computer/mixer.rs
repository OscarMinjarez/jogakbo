//! Sound: the volume of the PC and that of the program that plays, as in the volume mixer of Windows.
use super::microphone::Microphones;
use super::repeat::Repeat;
use crate::input::Command;
use serde_json::json;
use std::collections::HashMap;
use std::path::Path;
use std::ptr::null;
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, Instant};
use windows::core::{Interface, Result, PWSTR};
use windows::Win32::Foundation::{CloseHandle, S_OK};
use windows::Win32::Media::Audio::Endpoints::{IAudioEndpointVolume, IAudioMeterInformation};
use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;

const CHECK: Duration = Duration::from_secs(1);
/// How often the voice is measured, while some program listens to the microphone.
const LISTEN: Duration = Duration::from_millis(100);

/// Programs that play music or videos: file and name to show. YouTube and Netflix sound through
/// the browser.
const PLAYERS: [(&str, &str); 9] = [
    ("spotify", "Spotify"),
    ("chrome", "Chrome"),
    ("msedge", "Edge"),
    ("firefox", "Firefox"),
    ("brave", "Brave"),
    ("opera", "Opera"),
    ("vivaldi", "Vivaldi"),
    ("netflix", "Netflix"),
    ("vlc", "VLC"),
];

/// Works in its own thread, because sound can take a while to answer.
pub struct Mixer(Sender<Command>);

impl Mixer {
    /// output receives a line with the levels.
    pub fn start(output: impl FnMut(&str) + Send + 'static) -> Mixer {
        let (sender, commands) = channel();
        thread::spawn(move || {
            if unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok() {
                work(commands, output);
            }
        });
        Mixer(sender)
    }

    pub fn ask(&self, command: Command) {
        let _ = self.0.send(command);
    }
}

fn work(commands: Receiver<Command>, mut output: impl FnMut(&str)) {
    let mut programs = Programs::default();
    let mut microphones = Microphones::default();
    let mut levels = Repeat::default();
    let mut check_at = Instant::now() + CHECK;
    loop {
        let left = check_at.saturating_duration_since(Instant::now());
        let wait = if microphones.is_open() { left.min(LISTEN) } else { left };
        let first = match commands.recv_timeout(wait) {
            Ok(command) => Some(command),
            Err(RecvTimeoutError::Timeout) if Instant::now() < check_at => {
                microphones.listen(&mut output);
                continue;
            }
            Err(RecvTimeoutError::Timeout) => None,
            Err(RecvTimeoutError::Disconnected) => return,
        };
        check_at = Instant::now() + CHECK;
        let commands: Vec<Command> = first.into_iter().chain(commands.try_iter()).collect();
        microphones.update(&commands, &mut output);
        let Ok(mut channels) = programs.channels() else { continue };
        for command in &commands {
            obey(command, &mut channels);
        }
        levels.send(levels_line(&channels), &mut output);
    }
}

fn levels_line(channels: &[Channel]) -> String {
    let level = |channel: &Channel| json!({"name": channel.name, "level": (channel.level * 100.0).round(), "mute": channel.muted});
    format!("{}\n", json!({"volumes": channels.iter().map(level).collect::<Vec<_>>()}))
}

fn obey(command: &Command, channels: &mut [Channel]) {
    match command {
        Command::Level(name, percent) => {
            if let Some(channel) = find(channels, name) {
                let muted = channel.muted && *percent == 0;
                let _ = channel.set(*percent as f32 / 100.0, muted);
            }
        }
        Command::Mute(name, muted) => {
            if let Some(channel) = find(channels, name) {
                let _ = channel.set(channel.level, *muted);
            }
        }
        Command::Media("next") => press_key(VK_MEDIA_NEXT_TRACK),
        Command::Media("previous") => press_key(VK_MEDIA_PREV_TRACK),
        Command::Media(_) => press_key(VK_MEDIA_PLAY_PAUSE),
        Command::Open(_) | Command::ListApps | Command::Microphone { .. } => {} // others take care of them
    }
}

fn find<'a>(channels: &'a mut [Channel], name: &str) -> Option<&'a mut Channel> {
    channels.iter_mut().find(|channel| channel.name == name)
}

/// As if it was pressed on a keyboard with keys for the music.
fn press_key(key: VIRTUAL_KEY) {
    let event = |flags| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: key, dwFlags: flags, ..Default::default() } },
    };
    let events = [event(KEYEVENTF_EXTENDEDKEY), event(KEYEVENTF_EXTENDEDKEY | KEYEVENTF_KEYUP)];
    unsafe {
        SendInput(&events, size_of::<INPUT>() as i32);
    }
}

/// The PC or a program. A program can have several sounds open.
struct Channel {
    name: String,
    /// From 0 to 1.
    level: f32,
    muted: bool,
    is_playing: bool,
    control: Control,
}

enum Control {
    Computer(IAudioEndpointVolume),
    Program(Vec<ISimpleAudioVolume>),
}

impl Channel {
    fn computer(devices: &IMMDeviceEnumerator) -> Result<Channel> {
        unsafe {
            let output = devices.GetDefaultAudioEndpoint(eRender, eMultimedia)?;
            let volume: IAudioEndpointVolume = output.Activate(CLSCTX_ALL, None)?;
            Ok(Channel {
                name: "PC".into(),
                level: volume.GetMasterVolumeLevelScalar()?,
                muted: volume.GetMute()?.as_bool(),
                is_playing: false,
                control: Control::Computer(volume),
            })
        }
    }

    fn program(name: String, volume: ISimpleAudioVolume, is_playing: bool) -> Result<Channel> {
        unsafe {
            Ok(Channel {
                name,
                level: volume.GetMasterVolume()?,
                muted: volume.GetMute()?.as_bool(),
                is_playing,
                control: Control::Program(vec![volume]),
            })
        }
    }

    fn set(&mut self, level: f32, muted: bool) -> Result<()> {
        unsafe {
            match &self.control {
                Control::Computer(volume) => {
                    volume.SetMasterVolumeLevelScalar(level, null())?;
                    volume.SetMute(muted, null())?;
                }
                Control::Program(volumes) => {
                    for volume in volumes {
                        volume.SetMasterVolume(level, null())?;
                        volume.SetMute(muted, null())?;
                    }
                }
            }
        }
        (self.level, self.muted) = (level, muted);
        Ok(())
    }
}

/// Remembers what it already found out about the programs.
#[derive(Default)]
pub struct Programs {
    /// The player that each process is, if it is one.
    names: HashMap<u32, Option<&'static str>>,
    /// The one that is shown.
    player: String,
}

impl Programs {
    /// The PC and one player: the one that plays or, in silence, the last one that did.
    fn channels(&mut self) -> Result<Vec<Channel>> {
        let devices: IMMDeviceEnumerator =
            unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)? };
        let mut channels = vec![Channel::computer(&devices)?];
        let mut players = self.players(&devices)?;
        if let Some(i) = self.choose(&players) {
            let player = players.swap_remove(i);
            self.player = player.name.clone();
            channels.push(player);
        }
        Ok(channels)
    }

    /// To read how loud the one that plays is. None if none does.
    pub fn playing_meters(&mut self) -> Vec<IAudioMeterInformation> {
        let Ok(channels) = self.channels() else { return vec![] };
        let playing = channels.into_iter().find(|channel| channel.is_playing);
        match playing.map(|channel| channel.control) {
            Some(Control::Program(volumes)) => {
                volumes.iter().filter_map(|volume| volume.cast().ok()).collect()
            }
            _ => vec![],
        }
    }

    fn choose(&self, players: &[Channel]) -> Option<usize> {
        let is_last = |player: &Channel| player.name == self.player;
        players
            .iter()
            .position(|player| is_last(player) && player.is_playing)
            .or_else(|| players.iter().position(|player| player.is_playing))
            .or_else(|| players.iter().position(is_last))
            .or(if players.is_empty() { None } else { Some(0) })
    }

    /// In all the outputs: a program can use one that is not the usual.
    fn players(&mut self, devices: &IMMDeviceEnumerator) -> Result<Vec<Channel>> {
        let mut players: Vec<Channel> = vec![];
        let mut names = HashMap::new();
        for session in sessions(devices)? {
            let (Ok(process), Ok(state)) = (unsafe { session.GetProcessId() }, unsafe { session.GetState() })
            else {
                continue;
            };
            let is_system = unsafe { session.IsSystemSoundsSession() } == S_OK;
            if is_system || state == AudioSessionStateExpired {
                continue;
            }
            let name = self.names.get(&process).copied().unwrap_or_else(|| player_name(process));
            names.insert(process, name);
            let (Some(name), Ok(volume)) = (name, session.cast::<ISimpleAudioVolume>()) else { continue };
            let is_playing = state == AudioSessionStateActive;
            match players.iter_mut().find(|player| player.name == name) {
                Some(Channel { control: Control::Program(volumes), is_playing: any_playing, .. }) => {
                    volumes.push(volume);
                    *any_playing |= is_playing;
                }
                _ => players.push(Channel::program(name.into(), volume, is_playing)?),
            }
        }
        self.names = names;
        players.sort_by_key(|player| (player.name != "Spotify", player.name.to_lowercase()));
        Ok(players)
    }
}

/// Every program with sound open.
fn sessions(devices: &IMMDeviceEnumerator) -> Result<Vec<IAudioSessionControl2>> {
    let mut sessions = vec![];
    unsafe {
        let outputs = devices.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)?;
        for i in 0..outputs.GetCount()? {
            let Ok(manager) = outputs.Item(i)?.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None) else {
                continue;
            };
            let list = manager.GetSessionEnumerator()?;
            for i in 0..list.GetCount()? {
                sessions.extend(list.GetSession(i).and_then(|session| session.cast()));
            }
        }
    }
    Ok(sessions)
}

fn player_name(process: u32) -> Option<&'static str> {
    let path = program_path(process)?;
    let file = Path::new(&path).file_stem()?.to_str()?;
    PLAYERS.iter().find(|player| player.0.eq_ignore_ascii_case(file)).map(|player| player.1)
}

pub fn program_path(process: u32) -> Option<String> {
    let mut path = [0u16; 1024];
    let mut length = path.len() as u32;
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, process).ok()?;
        let result =
            QueryFullProcessImageNameW(handle, PROCESS_NAME_WIN32, PWSTR(path.as_mut_ptr()), &mut length);
        let _ = CloseHandle(handle);
        result.ok()?;
    }
    Some(String::from_utf16_lossy(&path[..length as usize]))
}
