//! The microphone of this PC: whether some program is listening, and muting it for all of them.
use super::repeat::Repeat;
use crate::input::Command;
use serde_json::json;
use std::ptr::null;
use windows::core::Result;
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::*;

#[derive(Default)]
pub struct Microphones {
    /// Those that were muted from the dock, by their Windows name.
    muted_here: Vec<String>,
    line: Repeat,
}

struct Microphone {
    id: String,
    volume: IAudioEndpointVolume,
    muted: bool,
    in_use: bool,
    /// The one that programs take unless another is chosen.
    is_usual: bool,
}

impl Microphones {
    /// Does what was asked and says how the microphone is.
    pub fn update(&mut self, commands: &[Command], output: &mut impl FnMut(&str)) {
        let Ok(mut microphones) = microphones() else { return };
        for command in commands {
            if let Command::Microphone { muted } = command {
                self.set(&mut microphones, *muted);
            }
        }
        if let Some(line) = describe(&microphones) {
            self.line.send(line, output);
        }
    }

    /// Mutes all of them, because a program can use one that is not the usual. Afterwards, those
    /// that were muted by other means stay as they were, except the usual one.
    fn set(&mut self, microphones: &mut [Microphone], muted: bool) {
        for microphone in microphones.iter_mut().filter(|microphone| microphone.muted != muted) {
            let was_here = self.muted_here.contains(&microphone.id);
            if !muted && !was_here && !microphone.is_usual && !microphone.in_use {
                continue;
            }
            if microphone.set_muted(muted).is_ok() && muted {
                self.muted_here.push(microphone.id.clone());
            }
        }
        if !muted {
            self.muted_here.clear();
        }
    }
}

impl Microphone {
    fn new(device: &IMMDevice, usual: &[String]) -> Result<Microphone> {
        unsafe {
            let id = device_id(device)?;
            let volume: IAudioEndpointVolume = device.Activate(CLSCTX_ALL, None)?;
            Ok(Microphone {
                muted: volume.GetMute()?.as_bool(),
                in_use: is_in_use(device).unwrap_or(false),
                is_usual: usual.contains(&id),
                volume,
                id,
            })
        }
    }

    fn set_muted(&mut self, muted: bool) -> Result<()> {
        unsafe { self.volume.SetMute(muted, null())? };
        self.muted = muted;
        Ok(())
    }
}

/// Muted only if nobody can hear anything: neither the usual ones nor those in use are open.
/// None if there is no microphone.
fn describe(microphones: &[Microphone]) -> Option<String> {
    let mut relevant = microphones.iter().filter(|mic| mic.is_usual || mic.in_use).peekable();
    relevant.peek()?;
    let muted = relevant.all(|mic| mic.muted);
    let in_use = microphones.iter().any(|mic| mic.in_use);
    Some(format!("{}\n", json!({"mic": {"muted": muted, "in_use": in_use}})))
}

fn microphones() -> Result<Vec<Microphone>> {
    unsafe {
        let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let usual: Vec<String> = [eConsole, eCommunications]
            .into_iter()
            .filter_map(|role| device_id(&devices.GetDefaultAudioEndpoint(eCapture, role).ok()?).ok())
            .collect();
        let active = devices.EnumAudioEndpoints(eCapture, DEVICE_STATE_ACTIVE)?;
        let count = active.GetCount()?;
        Ok((0..count).filter_map(|i| Microphone::new(&active.Item(i).ok()?, &usual).ok()).collect())
    }
}

fn is_in_use(device: &IMMDevice) -> Result<bool> {
    unsafe {
        let sessions = device.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None)?.GetSessionEnumerator()?;
        let is_active =
            |i| -> Result<bool> { Ok(sessions.GetSession(i)?.GetState()? == AudioSessionStateActive) };
        Ok((0..sessions.GetCount()?).any(|i| is_active(i).unwrap_or(false)))
    }
}

fn device_id(device: &IMMDevice) -> Result<String> {
    unsafe {
        let id = device.GetId()?;
        let text = id.to_string().unwrap_or_default();
        CoTaskMemFree(Some(id.0 as *const _));
        Ok(text)
    }
}
