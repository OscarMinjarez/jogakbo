//! Every process of Windows, as the task manager sees them.
use super::apps::Process;
use super::mixer::program_path;
use std::ffi::c_void;
use std::path::Path;
use std::ptr::null_mut;
use windows::core::{HSTRING, PCWSTR};
use windows::Wdk::System::SystemInformation::{NtQuerySystemInformation, SystemProcessInformation};
use windows::Win32::Foundation::STATUS_INFO_LENGTH_MISMATCH;
use windows::Win32::Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW};

/// Where each thing is in SYSTEM_PROCESS_INFORMATION, in 64 bits. Some have no public name.
const NEXT: usize = 0;
const PRIVATE_MEMORY: usize = 8;
const USER_TIME: usize = 40;
const KERNEL_TIME: usize = 48;
const NAME_BYTES: usize = 56;
const NAME: usize = 64;
const ID: usize = 80;
/// Windows counts time in tenths of a microsecond.
const TICKS_PER_SECOND: f64 = 1e7;

/// In a single question, which also tells about those that cannot be opened. Empty if it fails.
pub fn processes() -> Vec<Process> {
    const TRIES: usize = 8;
    let mut buffer: Vec<u64> = vec![0; 1 << 16];
    for _ in 0..TRIES {
        let bytes = buffer.len() * size_of::<u64>();
        let start = buffer.as_mut_ptr().cast::<c_void>();
        let mut needed = 0;
        let status =
            unsafe { NtQuerySystemInformation(SystemProcessInformation, start, bytes as u32, &mut needed) };
        if status == STATUS_INFO_LENGTH_MISMATCH {
            // with some more, because new ones can start meanwhile
            buffer = vec![0; (needed as usize).max(bytes) / size_of::<u64>() * 5 / 4];
            continue;
        }
        return if status.is_ok() { parse(&buffer) } else { vec![] };
    }
    vec![]
}

fn parse(buffer: &[u64]) -> Vec<Process> {
    let start = buffer.as_ptr() as u64;
    let bytes: Vec<u8> = buffer.iter().flat_map(|word| word.to_le_bytes()).collect();
    let number = |at: usize, length: usize| -> Option<u64> {
        let mut word = [0; 8];
        word[..length].copy_from_slice(bytes.get(at..at + length)?);
        Some(u64::from_le_bytes(word))
    };
    let read = |at: usize| -> Option<Process> {
        // the name is in the same buffer
        let name = number(at + NAME, 8)?.checked_sub(start)? as usize;
        let name = bytes.get(name..name.checked_add(number(at + NAME_BYTES, 2)? as usize)?)?;
        let name: Vec<u16> = name.as_chunks().0.iter().map(|&unit| u16::from_le_bytes(unit)).collect();
        let time = number(at + USER_TIME, 8)? + number(at + KERNEL_TIME, 8)?;
        Some(Process {
            id: number(at + ID, 8)? as u32,
            name: String::from_utf16_lossy(&name),
            memory: number(at + PRIVATE_MEMORY, 8)?,
            cpu_time: time as f64 / TICKS_PER_SECOND,
        })
    };
    let mut processes = vec![];
    let mut at = 0;
    loop {
        // the first one, without a name, is the time in which nothing is done
        processes.extend(read(at));
        match number(at + NEXT, 4) {
            Some(next) if next > 0 => at += next as usize,
            _ => return processes,
        }
    }
}

/// The name that people know: what the program says about itself or, without it, its file.
pub fn title(id: u32, name: &str) -> String {
    let description = program_path(id).and_then(|path| description(&path));
    description.unwrap_or_else(|| {
        let is_program = name.to_lowercase().ends_with(".exe");
        let stem = Path::new(name).file_stem().filter(|_| is_program);
        stem.map_or(name.into(), |stem| stem.to_string_lossy().into_owned())
    })
}

fn description(path: &str) -> Option<String> {
    let path = HSTRING::from(path);
    let mut data;
    unsafe {
        let size = GetFileVersionInfoSizeW(&path, None);
        if size == 0 {
            return None;
        }
        data = vec![0u8; size as usize];
        GetFileVersionInfoW(&path, None, size, data.as_mut_ptr().cast()).ok()?;
    }
    // in the first of its languages
    let languages: &[u16] = query(&data, r"\VarFileInfo\Translation", size_of::<u16>())?;
    let (language, page) = (languages.first()?, languages.get(1)?);
    let text = query(&data, &format!(r"\StringFileInfo\{language:04x}{page:04x}\FileDescription"), 1)?;
    let text = String::from_utf16_lossy(text);
    let text = text.split('\0').next().unwrap_or("").trim();
    (!text.is_empty()).then(|| text.to_string())
}

/// unit: what Windows counts to say how long the value is, in bytes; 1 stands for letters.
fn query<'a>(data: &'a [u8], name: &str, unit: usize) -> Option<&'a [u16]> {
    let name = HSTRING::from(name);
    let mut value = null_mut();
    let mut length = 0;
    unsafe {
        let is_there =
            VerQueryValueW(data.as_ptr().cast(), PCWSTR(name.as_ptr()), &mut value, &mut length).as_bool();
        // it points inside of the data
        (is_there && !value.is_null() && length > 0)
            .then(|| std::slice::from_raw_parts(value.cast::<u16>(), length as usize / unit))
    }
}
