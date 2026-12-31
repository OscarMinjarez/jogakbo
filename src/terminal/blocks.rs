//! The smaller version, for terminals without images: only music and Claude, with half blocks.
use super::{clear_screen, Size};
use crate::graphics::{theme, Image, Pixel, ART_WIDTH};
use crate::lang::tr;
use crate::tiles::claude::{self, Activity};
use crate::tiles::music::{draw_bars, Artwork, Music, Rhythm, Track, COVER_WIDTH, SPAN};
use std::path::Path;
use unicode_width::UnicodeWidthChar;

const NO_COLOR: &str = "\x1b[0m";
const UPPER_HALF: char = '\u{2580}';
const THICK_LINE: &str = "\u{2501}";
/// Rows of the scene of Claude that are drawn, and rows of the cover above the text.
const SCENE_ROWS: usize = 52;
const COVER_ROWS: usize = 44;
/// The least it needs; from the full size on, the drawings are not reduced.
const SMALLEST: Size = (59, 15);
const FULL: Size = (116, 26);

pub struct BlockView {
    music: Music,
    /// The lines already in the terminal.
    shown: Vec<String>,
    activity: Option<Activity>,
    claude_step: i32,
    step: i32,
}

impl BlockView {
    pub fn new() -> BlockView {
        BlockView { music: Music::without_buttons(), shown: vec![], activity: None, claude_step: 0, step: 0 }
    }

    /// Everything will be written again.
    pub fn forget(&mut self) {
        self.shown.clear();
    }

    /// What must be written to show the current state.
    pub fn draw(&mut self, run: &Path, (columns, rows): Size, now: f64) -> String {
        let activity = claude::current(run, now);
        self.music.load(run, now);
        self.music.follow_rhythm(run, now);
        if !self.activity.as_ref().is_some_and(|before| activity.continues(before)) {
            self.claude_step = 1;
        }
        let (lines, left) = if columns < SMALLEST.0 || rows < SMALLEST.1 {
            (vec![tr("Enlarge the window").chars().take(columns).collect()], 0)
        } else {
            let reduction = if columns >= FULL.0 && rows >= FULL.1 { 1 } else { 2 };
            let music = self.music_lines(now, reduction);
            let claude = claude_lines(&activity, self.claude_step, reduction);
            let width = (COVER_WIDTH + ART_WIDTH) / reduction;
            let space = (columns - width).min(40);
            (side_by_side(&music, COVER_WIDTH / reduction, space, &claude), (columns - width - space) / 2)
        };
        if !activity.state.is_asleep() || self.step % 3 == 0 {
            self.claude_step += 1;
        }
        self.activity = Some(activity);
        self.step += 1;
        self.update(lines, left, rows)
    }

    /// Only the lines that changed.
    fn update(&mut self, lines: Vec<String>, left: usize, rows: usize) -> String {
        let mut output = String::new();
        if self.shown.len() != lines.len() {
            self.shown = vec![String::new(); lines.len()];
            output += &clear_screen(crate::graphics::BLACK);
        }
        let top = rows.saturating_sub(lines.len()) / 2;
        for (i, (line, shown)) in lines.iter().zip(&self.shown).enumerate() {
            if line != shown {
                output += &format!("\x1b[{};{}H{line}{NO_COLOR}", top + i + 1, left + 1);
            }
        }
        self.shown = lines;
        output
    }

    fn music_lines(&mut self, now: f64, reduction: usize) -> Vec<String> {
        let position = self.music.position(now);
        match self.music.playing(SPAN, now) {
            Some((track, artwork, rhythm)) => track_lines((track, artwork, rhythm), now, position, reduction),
            None => {
                let width = COVER_WIDTH / reduction;
                let mut lines = vec![
                    text_line("", width, theme().gray, theme().empty, 0);
                    COVER_ROWS / reduction / 2 + 4
                ];
                let middle = lines.len() / 2;
                lines[middle] =
                    text_line(&centered(tr("No music"), width), width, theme().gray, theme().empty, 0);
                lines
            }
        }
    }
}

fn track_lines(
    (track, artwork, rhythm): (&Track, &Artwork, &Rhythm),
    now: f64,
    position: f64,
    reduction: usize,
) -> Vec<String> {
    const LETTERS_PER_SECOND: f64 = 3.0;
    let width = COVER_WIDTH / reduction;
    let scroll = ((now - artwork.since - 3.0) * LETTERS_PER_SECOND).max(0.0) as usize;
    let mut lines =
        image_lines(&draw_bars(track, artwork, rhythm, reduction, 0), artwork.bars_bottom, reduction);

    let title = text_line(&track.title, width, theme().bright, theme().background, scroll);
    lines.push(format!("\x1b[1m{title}\x1b[22m"));
    lines.push(text_line(&track.artist, width, theme().text, theme().background, scroll));

    let progress = if track.duration > 0.0 { position / track.duration } else { 0.0 };
    let filled = ((width as f64 * progress) as usize).min(width);
    let bar =
        |length: usize, color| text_line(&THICK_LINE.repeat(length), length, color, theme().background, 0);
    lines.push(bar(filled, artwork.bar_color) + &bar(width - filled, theme().border));

    let (source, color) = track.source();
    let source_width = text_width(source).min(width);
    let time =
        text_line(&track.time_text(position), width - source_width, theme().text, theme().background, 0);
    lines.push(time + &text_line(source, source_width, color, theme().background, 0));
    lines
}

fn claude_lines(activity: &Activity, step: i32, reduction: usize) -> Vec<String> {
    let width = ART_WIDTH / reduction;
    let (text, color) = activity.caption();
    let mut lines = image_lines(&activity.scene(step), SCENE_ROWS, reduction);
    lines.push(text_line(&centered(&text, width), width, color, theme().ground, 0));
    lines
}

fn side_by_side(left: &[String], left_width: usize, space: usize, right: &[String]) -> Vec<String> {
    let blank = format!("{NO_COLOR}{}", " ".repeat(left_width));
    let space = " ".repeat(space);
    let line = |i: usize| {
        let right = right.get(i).map_or("", String::as_str);
        format!("{}{NO_COLOR}{space}{right}", left.get(i).unwrap_or(&blank))
    };
    (0..left.len().max(right.len())).map(line).collect()
}

/// The first rows of an image, with two pixels in each cell. Reduced, it skips pixels.
fn image_lines(image: &Image, rows: usize, reduction: usize) -> Vec<String> {
    let first = reduction / 2;
    let image_line = |y: usize| {
        let (upper, lower) = (image.row(y), image.row(y + reduction));
        let mut line = String::new();
        let mut last = None;
        for x in (first..image.width).step_by(reduction) {
            let colors = (upper[x], lower[x]);
            if last != Some(colors) {
                line += &set_colors(colors.0, colors.1);
                last = Some(colors);
            }
            line.push(UPPER_HALF);
        }
        line
    };
    (first..rows - reduction).step_by(2 * reduction).map(image_line).collect()
}

/// A text that takes exactly this many cells. If it does not fit, it is shifted to scroll.
fn text_line(text: &str, width: usize, color: Pixel, background: Pixel, shift: usize) -> String {
    let mut letters: Vec<char> = text.chars().filter(|&letter| !is_control(letter)).collect();
    if letters.iter().map(letter_width).sum::<usize>() > width {
        letters.extend("    ".chars());
        let shift = shift % letters.len();
        letters.rotate_left(shift);
    }
    let mut line = String::new();
    let mut used = 0;
    for letter in &letters {
        if used + letter_width(letter) > width {
            break;
        }
        line.push(*letter);
        used += letter_width(letter);
    }
    format!("{}{line}{}", set_colors(color, background), " ".repeat(width - used))
}

/// Codes that could change the terminal, or the direction of the text.
fn is_control(letter: char) -> bool {
    letter.is_control()
        || matches!(
            letter,
            '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}'
        )
}

fn letter_width(letter: &char) -> usize {
    letter.width().unwrap_or(0)
}

fn text_width(text: &str) -> usize {
    text.chars().map(|letter| letter_width(&letter)).sum()
}

fn centered(text: &str, width: usize) -> String {
    " ".repeat(width.saturating_sub(text_width(text)) / 2) + text
}

fn set_colors(color: Pixel, background: Pixel) -> String {
    let [blue, green, red, _] = color.to_le_bytes();
    let [back_blue, back_green, back_red, _] = background.to_le_bytes();
    format!("\x1b[38;2;{red};{green};{blue};48;2;{back_red};{back_green};{back_blue}m")
}
