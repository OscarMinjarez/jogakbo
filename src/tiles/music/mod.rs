//! What is playing: the cover behind, bars that dance in front, title, artist and progress.
mod bars;
mod buttons;
mod company;
mod favorites;
mod lyrics;
mod rhythm;
mod signature;
mod style;

use super::{load_json, modified, seconds, LINE_HEIGHT};
use crate::graphics::{font, theme, Font, Image, Pixel, Span, CLEAR, GRAY, GREEN, TEXT, WHITE, YELLOW};
use crate::input::Command;
use crate::lang::tr;
use crate::receive::base64;
use lyrics::{Lyrics, Song, Timing};
use serde_json::Value;
use std::rc::Rc;
use std::{path::Path, time::SystemTime};
use style::{Heard, Styles};

pub use bars::draw as draw_bars;
pub use company::Company;
pub use favorites::Favorites;
pub use lyrics::{Mouth, Voice};
pub use rhythm::{Energy, Moment, Rhythm};
pub use signature::{Part, Signature};
pub use style::tempo::USUAL as USUAL_TEMPO;
pub use style::Style;

/// Real pixels of each fat pixel of the cover.
const COVER_SCALE: usize = 6;
/// Size of the cover sent by the PC, in fat pixels: what a tile of 2x2 needs.
pub const COVER_WIDTH: usize = 58;
pub const COVER_HEIGHT: usize = 63;
/// The same cover for the smooth themes, if the PC sends it: half of the real pixels of that tile.
pub const PHOTO_WIDTH: usize = 174;
pub const PHOTO_HEIGHT: usize = 189;
const PHOTO_SCALE: usize = 2;
/// The usual size of this tile.
pub const SPAN: Span = Span::new(2, 2);
/// Height of the title, the artist and the progress, below the bars.
const TEXT_AREA: usize = 114;

/// The PC repeats what is playing: without news for this long, nothing is.
const EXPIRE_SECONDS: f64 = 30.0;
const MARGIN: usize = 12;
/// A button that was pressed stays lit this long.
const PRESSED_SECONDS: f64 = 0.4;
const TITLE_HEIGHT: usize = 32;

pub struct Track {
    pub playing: bool,
    app: String,
    pub title: String,
    pub artist: String,
    position: f64,
    pub duration: f64,
    cover: Option<Image>,
    /// The color that takes the most of the cover.
    main_color: Option<Pixel>,
    /// Which photo it has, if any.
    photo_id: Option<u64>,
}

/// What only changes with the song or when pausing.
pub struct Artwork {
    span: Span,
    /// Row of the background where the bars stand.
    pub bars_bottom: usize,
    pub background: Image,
    /// The same in real pixels and without steps, for the smooth themes.
    backdrop: Option<Image>,
    pub bar_color: Pixel,
    title: Image,
    artist: Image,
    /// When the song was first seen, for the text that scrolls.
    pub since: f64,
}

pub struct Music {
    small: Rc<Font>,
    medium: Rc<Font>,
    large: Rc<Font>,
    stamp: Option<SystemTime>,
    /// When the data arrived.
    received: f64,
    track: Option<Track>,
    /// The last photo that arrived, and which one it is.
    photo: Option<(u64, Image)>,
    photo_stamp: Option<SystemTime>,
    artwork: Option<Artwork>,
    song: Option<[String; 3]>,
    song_since: f64,
    has_buttons: bool,
    lyrics: Lyrics,
    styles: Styles,
    rhythm: Rhythm,
    favorites: Favorites,
    /// How much sooner or later they go.
    timing: Timing,
    /// Whether they go over the cover.
    has_lyrics_over: bool,
    /// The last button that was pressed, and when.
    pressed: Option<(usize, f64)>,
}

impl Track {
    fn from_json(data: &Value) -> Option<Track> {
        let text = |name: &str| data[name].as_str().unwrap_or("").to_string();
        let playing = match data["state"].as_str()? {
            "playing" => true,
            "paused" => false,
            _ => return None,
        };
        let cover = read_image(&data["img"], COVER_WIDTH, COVER_HEIGHT);
        Some(Track {
            playing,
            app: text("app"),
            title: text("title"),
            artist: text("artist"),
            position: data["pos"].as_f64()?,
            duration: data["dur"].as_f64()?,
            main_color: cover.as_ref().map(lyrics::main_color),
            cover,
            photo_id: data["img"]["photo"].as_u64(),
        })
    }

    /// Where the music comes from, or that it is paused, and its color.
    pub fn source(&self) -> (&str, Pixel) {
        let color = if self.app == "Spotify" { GREEN } else { YELLOW };
        let text = match self.app.as_str() {
            _ if !self.playing => tr("Paused"),
            "Browser" => tr("Browser"),
            app => app,
        };
        (text, color)
    }

    /// To look for its lyrics. What plays in a browser is not sent anywhere.
    fn song(&self) -> Option<Song> {
        if self.app == "Spotify" {
            Song::new(&self.title, &self.artist, self.duration)
        } else {
            None
        }
    }

    pub fn time_text(&self, position: f64) -> String {
        if self.duration > 0.0 {
            format!("{} / {}", minutes(position), minutes(self.duration))
        } else {
            minutes(position)
        }
    }
}

/// The PC sends blue, green and red of each pixel.
fn read_image(data: &Value, width: usize, height: usize) -> Option<Image> {
    if data["w"] != width || data["h"] != height {
        return None;
    }
    let bytes = base64::decode(data["px"].as_str()?)?;
    let colors = bytes.as_chunks().0.iter();
    let pixels: Vec<Pixel> =
        colors.map(|&[blue, green, red]| Pixel::from_le_bytes([blue, green, red, 255])).collect();
    (pixels.len() == width * height).then_some(Image { width, height, pixels })
}

fn minutes(seconds: f64) -> String {
    format!("{}:{:02}", seconds as i64 / 60, seconds as i64 % 60)
}

impl Music {
    pub fn new() -> Music {
        Music {
            small: font::small(),
            medium: font::medium(),
            large: font::large(),
            stamp: None,
            received: 0.0,
            track: None,
            photo: None,
            photo_stamp: None,
            artwork: None,
            song: None,
            song_since: 0.0,
            has_buttons: true,
            lyrics: Lyrics::default(),
            styles: Styles::default(),
            rhythm: Rhythm::default(),
            favorites: Favorites::default(),
            timing: Timing::default(),
            has_lyrics_over: false,
            pressed: None,
        }
    }

    /// For where nothing can be touched.
    pub fn without_buttons() -> Music {
        Music { has_buttons: false, ..Music::new() }
    }

    /// What to do when this point is touched: a button or, in the rest, opening Spotify; what
    /// plays in the browser is paused, as when a video is touched.
    pub fn tap(&mut self, span: Span, x: i32, y: i32, now: f64) -> Command {
        let button = buttons::at(span, buttons::top(span, TEXT_AREA), x, y).filter(|_| self.track.is_some());
        if let Some(button) = button {
            self.pressed = Some((button, now));
            return Command::Media(buttons::ACTIONS[button]);
        }
        if self.track.as_ref().is_some_and(|track| track.app == "Spotify") {
            return Command::Open("spotify");
        }
        self.pressed = Some((buttons::PLAY, now));
        Command::Media("play")
    }

    pub fn load(&mut self, run: &Path, now: f64) {
        let path = run.join(".music");
        let Some(stamp) = modified(&path).filter(|&stamp| now - seconds(stamp) <= EXPIRE_SECONDS) else {
            self.track = None;
            self.stamp = None;
            return;
        };
        if self.stamp != Some(stamp) {
            self.stamp = Some(stamp);
            self.received = seconds(stamp);
            self.artwork = None;
            self.track = load_json(&path).as_ref().and_then(Track::from_json);
        }
        if theme().is_smooth {
            self.load_photo(run);
        }
    }

    /// Only the smooth themes need it.
    fn load_photo(&mut self, run: &Path) {
        let path = run.join(".photo");
        let stamp = modified(&path);
        if self.photo_stamp == stamp {
            return;
        }
        self.photo_stamp = stamp;
        self.artwork = None;
        self.photo = load_json(&path)
            .and_then(|data| Some((data["id"].as_u64()?, read_image(&data, PHOTO_WIDTH, PHOTO_HEIGHT)?)));
    }

    pub fn is_playing(&self) -> bool {
        self.track.as_ref().is_some_and(|track| track.playing)
    }

    /// Color of the bars, taken from the cover.
    pub fn color(&self) -> Pixel {
        self.artwork
            .as_ref()
            .filter(|_| self.track.is_some())
            .map_or(theme().accent, |artwork| artwork.bar_color)
    }

    /// Second of the song.
    pub fn position(&self, now: f64) -> f64 {
        let Some(track) = &self.track else { return 0.0 };
        let elapsed = if track.playing { now - self.received } else { 0.0 };
        let position = track.position + elapsed;
        if track.duration > 0.0 { position.min(track.duration) } else { position }.max(0.0)
    }

    /// What is playing, with its artwork ready to draw.
    pub fn playing(&mut self, span: Span, now: f64) -> Option<(&Track, &Artwork, &Rhythm)> {
        let text_top = self.text_top(span);
        let track = self.track.as_ref()?;
        if self.artwork.as_ref().is_none_or(|artwork| artwork.span != span) {
            let song = [&track.title, &track.artist, &track.app].map(String::clone);
            if self.song.as_ref() != Some(&song) {
                self.song = Some(song);
                self.song_since = now;
            }
            let photo = self.photo.as_ref().filter(|(id, _)| track.photo_id == Some(*id));
            let photo = photo.map(|(_, image)| image);
            self.artwork = Some(make_artwork(
                (track, photo),
                span,
                text_top,
                &self.small,
                &self.medium,
                self.song_since,
            ));
        }
        Some((self.track.as_ref()?, self.artwork.as_ref()?, &self.rhythm))
    }

    /// Where the title starts.
    fn text_top(&self, span: Span) -> usize {
        let buttons = if self.has_buttons && span.rows > 1 { buttons::AREA } else { 0 };
        span.height() - TEXT_AREA - buttons
    }

    pub fn render(&mut self, span: Span, now: f64) -> Image {
        let position = self.position(now);
        if self.playing(span, now).is_none() {
            return self.render_silence(span);
        }
        let (Some(track), Some(artwork)) = (&self.track, &self.artwork) else { unreachable!() };
        let mut tile = Image::new(span.width(), span.height(), theme().background);
        // in a low tile, the buttons take the place of the bars, and there is no room for lyrics
        let lyrics = self.lyrics.text().filter(|_| self.has_lyrics_over && span.rows > 1);
        let bars_top = if lyrics.is_some() { lyrics::HEIGHT / COVER_SCALE } else { 0 };
        if let Some(backdrop) = &artwork.backdrop {
            tile.paste(backdrop, 0, 0);
            if span.rows > 1 {
                bars::draw_smooth(&mut tile, track, artwork, &self.rhythm, bars_top);
            }
        } else if span.rows > 1 {
            tile.paste(&draw_bars(track, artwork, &self.rhythm, 1, bars_top).upscale(COVER_SCALE), 0, 0);
        } else {
            tile.paste(&artwork.background.upscale(COVER_SCALE), 0, 0);
        }
        if let Some(text) = lyrics {
            text.draw(&mut tile, position + self.timing.offset, [&self.large, &self.medium, &self.small]);
        }

        let top = self.text_top(span);
        let width = tile.width - 2 * MARGIN;
        let elapsed = now - artwork.since;
        tile.paste(&scrolled(&artwork.title, width, elapsed), MARGIN, top + 8);
        tile.paste(&scrolled(&artwork.artist, width, elapsed), MARGIN, top + 40);
        draw_progress(&mut tile, track, artwork.bar_color, position, top + 72);

        let (source, color) = track.source();
        let source = self.small.line(source, LINE_HEIGHT, color, CLEAR);
        let time = self.small.line(&track.time_text(position), LINE_HEIGHT, TEXT, CLEAR);
        tile.paste(&time, MARGIN, top + 84);
        if time.width + source.width < width || span == SPAN {
            tile.paste(&source, MARGIN + width - source.width.min(width), top + 84);
        }
        let is_lit = |&(_, since): &(usize, f64)| (0.0..PRESSED_SECONDS).contains(&(now - since));
        let pressed = self.pressed.filter(is_lit).map(|(button, _)| button);
        let buttons_top = buttons::top(span, TEXT_AREA);
        buttons::draw(&mut tile, buttons_top, track.playing, artwork.bar_color, pressed);
        tile
    }

    /// Whether to look in other places for the lyrics that lrclib.net does not have.
    /// offset: how many seconds sooner they go.
    pub fn with_lyrics_options(mut self, has_backup: bool, offset: Option<&str>) -> Music {
        self.lyrics.has_backup = has_backup;
        self.timing = Timing::parse(offset);
        self
    }

    /// can_ask: whether the style of what is not known can be asked to Apple Music.
    pub fn with_style_search(mut self, can_ask: bool) -> Music {
        self.styles.can_ask = can_ask;
        self
    }

    /// Remembers what is heard the most.
    pub fn with_favorites(mut self, favorites: Favorites) -> Music {
        self.favorites = favorites;
        self
    }

    pub fn follow_favorites(&mut self, now: f64) {
        if let Some(track) = self.track.as_ref().filter(|track| track.playing) {
            self.favorites.follow(&track.title, &track.artist, now);
        }
    }

    pub fn is_favorite(&self) -> bool {
        self.favorites.is_favorite()
    }

    /// To notice that it is another one. None if nothing plays.
    pub fn song_name(&self) -> Option<String> {
        let track = self.track.as_ref().filter(|track| track.playing)?;
        Some(format!("{} - {}", track.title, track.artist))
    }

    /// Seconds until the song ends, if it is known.
    pub fn remaining(&self, now: f64) -> Option<f64> {
        let track = self.track.as_ref().filter(|track| track.duration > 0.0)?;
        Some(track.duration - self.position(now))
    }

    pub fn company(&self) -> Company {
        let track = self.track.as_ref();
        track.map_or(Company::Alone, |track| Company::new(&track.title, &track.artist, self.style()))
    }

    /// If everybody dances this song in the same way, and which part of it this is.
    pub fn signature(&self, now: f64) -> Option<(Signature, Part)> {
        let track = self.track.as_ref()?;
        let signature = Signature::new(&track.title, &track.artist)?;
        let lines = self.lyrics.text().and_then(|text| text.lines());
        let position = self.position(now) + self.timing.offset;
        Some((signature, signature.part(lines, position, track.duration)))
    }

    /// Looks for the style of what is playing.
    pub fn follow_style(&mut self, now: f64) {
        let track = self.track.as_ref().filter(|track| track.playing);
        let heard = track.map(|track| Heard {
            title: track.title.clone(),
            artist: track.artist.clone(),
            is_in_browser: track.app != "Spotify",
            song: track.song(),
        });
        self.styles.follow(heard, now);
    }

    /// How the song moves now, for the bars and for the cat.
    pub fn follow_rhythm(&mut self, run: &Path, now: f64) {
        let Some(track) = self.track.as_ref().filter(|track| track.playing) else { return };
        let usual_tempo = self.styles.style().map_or(USUAL_TEMPO, Style::usual_tempo);
        self.rhythm.follow(run, &track.title, usual_tempo, now);
    }

    pub fn moment(&self, now: f64) -> Moment {
        let position = self.position(now) + self.timing.offset;
        let text = self.lyrics.text();
        let voice = text.map_or(Voice::Unknown, |text| text.voice(position));
        self.rhythm.moment(voice, text.map_or(0, |text| text.line(position)))
    }

    /// None if it is not known.
    pub fn style(&self) -> Option<Style> {
        self.styles.style()
    }

    /// Looks for the lyrics of what is playing, to show them over the cover or in their own tile.
    pub fn follow_lyrics(&mut self, over: bool, in_tile: bool, now: f64) {
        self.has_lyrics_over = over;
        self.lyrics.is_enabled = over || in_tile;
        self.lyrics.follow(self.track.as_ref().and_then(Track::song), &self.small, now);
    }

    /// The tile of the lyrics.
    pub fn render_lyrics(&self, span: Span, now: f64) -> Image {
        let status = self.lyrics.status(now);
        let color = self.track.as_ref().filter(|track| track.app == "Spotify");
        let color = color.and_then(|track| track.main_color).unwrap_or(theme().background);
        lyrics::draw_tile(
            span,
            &status,
            (self.position(now), now),
            &self.timing,
            color,
            [&self.large, &self.medium, &self.small],
        )
    }

    /// Shows the buttons to move the lyrics in time, or uses them. The new value to save, if any.
    pub fn tap_lyrics(&mut self, span: Span, x: i32, y: i32, now: f64) -> Option<String> {
        self.timing.tap(span, x, y, now).then(|| self.timing.offset.to_string())
    }

    /// A musical note.
    fn render_silence(&self, span: Span) -> Image {
        const NOTE: [(i32, i32, i32, i32); 5] =
            [(5, 2, 2, 18), (17, 0, 2, 18), (5, 0, 14, 4), (0, 18, 7, 5), (12, 16, 7, 5)];
        const TEXT_HEIGHT: usize = 84;
        let mut tile = Image::new(span.width(), span.height(), theme().empty);
        let (width, height) = (tile.width / COVER_SCALE, tile.height / COVER_SCALE);
        let mut art = Image::new(width, height, theme().empty);
        let (left, top) = ((width as i32 - 20) / 2, ((height as i32 - 14) / 2 - 8).max(1));
        for (x, y, width, height) in NOTE {
            art.rect(left + x, top + y, width, height, theme().border);
        }
        tile.paste(&art.enlarge(COVER_SCALE), 0, 0);
        let text_height = if span.rows == 1 { LINE_HEIGHT } else { TEXT_HEIGHT };
        let text = self.small.centered(tr("No music"), tile.width, text_height, GRAY, theme().empty);
        tile.paste(&text, 0, tile.height - text_height);
        tile
    }
}

fn draw_progress(tile: &mut Image, track: &Track, color: Pixel, position: f64, y: usize) {
    let width = tile.width - 2 * MARGIN;
    let (x, y, height) = (MARGIN as i32, y as i32, COVER_SCALE as i32);
    tile.pill(x, y, width as i32, height, GRAY);
    if track.duration > 0.0 {
        let blocks = width as f64 / COVER_SCALE as f64 * position / track.duration;
        tile.pill(x, y, (blocks as usize * COVER_SCALE) as i32, height, color);
    }
}

/// Text that does not fit waits 3 s and then scrolls in a loop.
fn scrolled(text: &Image, width: usize, elapsed: f64) -> Image {
    const WAIT_SECONDS: f64 = 3.0;
    const PIXELS_PER_SECOND: f64 = 30.0;
    const SPACE: usize = 48; // between the end and the beginning
    const REST: usize = 90; // pixels it waits in each turn

    let mut image = Image::new(width, text.height, CLEAR);
    if text.width <= width {
        image.paste(text, 0, 0);
        return image;
    }
    let turn = text.width + SPACE;
    let moved = ((elapsed - WAIT_SECONDS) * PIXELS_PER_SECOND).max(0.0) as usize;
    let offset = (moved % (turn + REST)).saturating_sub(REST);
    for y in 0..text.height {
        for x in 0..width {
            let from = (offset + x) % turn;
            if from < text.width {
                image.pixels[y * width + x] = text.row(y)[from];
            }
        }
    }
    image
}

fn make_artwork(
    (track, photo): (&Track, Option<&Image>),
    span: Span,
    text_top: usize,
    small: &Font,
    medium: &Font,
    since: f64,
) -> Artwork {
    let (width, height) = (span.width().div_ceil(COVER_SCALE), span.height().div_ceil(COVER_SCALE));
    let bars_bottom = text_top / COVER_SCALE;
    let mut background = match &track.cover {
        Some(cover) => fill(cover, width, height),
        None => Image::new(width, height, theme().background),
    };
    dim_cover(&mut background, bars_bottom, track.playing, 1);
    let backdrop = theme().is_smooth.then(|| match photo {
        Some(photo) => {
            let scale = COVER_SCALE / PHOTO_SCALE;
            let mut photo = fill(photo, width * scale, height * scale);
            dim_cover(&mut photo, bars_bottom, track.playing, scale);
            photo.enlarge_photo(PHOTO_SCALE)
        }
        None => background.enlarge_photo(COVER_SCALE),
    });
    let mut title = medium.clean(&track.title);
    if title.is_empty() {
        title.push('?');
    }
    Artwork {
        span,
        bars_bottom,
        background,
        backdrop,
        bar_color: track.cover.as_ref().map_or(theme().accent, vivid_color),
        title: medium.line(&title, TITLE_HEIGHT, WHITE, CLEAR),
        artist: small.line(&small.clean(&track.artist), LINE_HEIGHT, TEXT, CLEAR),
        since,
    }
}

/// The image in another size, without deforming it: what is left over is cut on both sides.
fn fill(image: &Image, width: usize, height: usize) -> Image {
    let scale = (width as f64 / image.width as f64).max(height as f64 / image.height as f64);
    let source = |position: usize, new: usize, old: usize| {
        let from_center = (position as f64 + 0.5 - new as f64 / 2.0) / scale;
        ((old as f64 / 2.0 + from_center) as usize).min(old - 1)
    };
    let mut result = Image::new(width, height, theme().background);
    for y in 0..height {
        for x in 0..width {
            let row = image.row(source(y, height, image.height));
            result.pixels[y * width + x] = row[source(x, width, image.width)];
        }
    }
    result
}

/// The most vivid color of the cover, lightened so that it stands out.
fn vivid_color(cover: &Image) -> Pixel {
    let mut best = (-1, 0);
    for x in 0..cover.width {
        for y in 0..cover.height {
            let color = cover.row(y)[x];
            let [blue, green, red, _] = color.to_le_bytes().map(i32::from);
            let (max, min) = (red.max(green).max(blue), red.min(green).min(blue));
            let vividness = (max - min) * 2 + max;
            if vividness > best.0 {
                best = (vividness, color);
            }
        }
    }
    let [blue, green, red, _] = best.1.to_le_bytes().map(u32::from);
    let max = red.max(green).max(blue).max(1);
    let light = |value: u32| (40 + value * 215 / max).min(255) as u8;
    Pixel::from_le_bytes([light(blue), light(green), light(red), 255])
}

/// Darkens the cover a bit, more towards the bottom so that the text is readable.
/// scale: how many of its pixels are in a fat one.
fn dim_cover(cover: &mut Image, bars_bottom: usize, playing: bool, scale: usize) {
    let (width, bright) = (cover.width, bars_bottom - 8);
    for (i, pixel) in cover.pixels.iter_mut().enumerate() {
        let y = i / width;
        let depth = ((y + 1) as f64 / scale as f64 - bright as f64).max(0.0);
        let light = (0.75 - depth * 0.06).max(0.22);
        let light = light * if playing { 1.0 } else { 0.45 };
        let [blue, green, red, _] = pixel.to_le_bytes().map(|value| (value as f64 * light) as u8);
        *pixel = Pixel::from_le_bytes([blue, green, red, 255]);
    }
}
