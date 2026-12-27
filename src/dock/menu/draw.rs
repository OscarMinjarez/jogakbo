//! How the menu looks.
use super::editor::Control;
use super::{value_rect, Choice, Menu, Screen, Target, HINT_HEIGHT, MARGIN, TOP};
use crate::dock::canvas::Rect;
use crate::graphics::{
    font, Font, Grid, Image, Pixel, BACKGROUND, BLACK, BORDER, CLEAR, EMPTY, GRAY, GREEN, GROUND, ORANGE,
    RED, TEXT, TILE_HEIGHT, WHITE,
};
use crate::lang::tr;
use crate::tiles::custom::{COLORS, ICON};

const PADDING: usize = 12;

struct Fonts {
    small: Font,
    medium: Font,
}

impl Fonts {
    /// The text in the middle of a rectangle, with the largest letters that fit.
    fn center(&self, image: &mut Image, rect: &Rect, text: &str, color: Pixel) {
        let width = rect.width.saturating_sub(8);
        let font = if self.medium.text_width(text) <= width { &self.medium } else { &self.small };
        let line = font.line(&font.cut(text, width), rect.height, color, CLEAR);
        image.paste(&line, rect.x + (rect.width - line.width.min(rect.width)) / 2, rect.y);
    }

    /// The same from the left.
    fn left(&self, image: &mut Image, rect: &Rect, text: &str, color: Pixel) {
        let width = rect.width.saturating_sub(2 * PADDING);
        let font = if self.medium.text_width(text) <= width { &self.medium } else { &self.small };
        image.paste(&font.line(&font.cut(text, width), rect.height, color, CLEAR), rect.x + PADDING, rect.y);
    }
}

impl Menu {
    /// previews: the tiles of the choices that are seen. edited: the one whose options are open.
    pub fn draw(&self, grid: &Grid, previews: Vec<Image>, edited: Option<Image>, has_keys: bool) -> Image {
        let fonts = Fonts { small: font::small(), medium: font::medium() };
        let mut image = Image::new(grid.width, grid.height, BLACK);
        let targets = self.targets(grid);
        let page = self.page(grid);
        let mut buttons_left = grid.width;
        for (target, rect) in &targets {
            let is_pressed = self.pressed == Some(*target);
            match target {
                Target::Close => draw_cross(&mut image, rect.x, rect.y, rect.width),
                Target::NextPage => draw_button(&mut image, &fonts, rect, ">", WHITE, is_pressed),
                Target::PreviousPage => draw_button(&mut image, &fonts, rect, "<", WHITE, is_pressed),
                Target::Item(i) => match &self.screen {
                    Screen::Choose(choices) => {
                        let preview = previews.get(i - page.start);
                        self.draw_choice(&mut image, &fonts, rect, *i, &choices[*i], preview);
                    }
                    Screen::Edit(_) => self.draw_row(&mut image, &fonts, rect, *i),
                },
                // drawn with their row
                Target::Value(..) | Target::Step(..) => {}
            }
            if matches!(target, Target::Close | Target::NextPage | Target::PreviousPage) {
                buttons_left = buttons_left.min(rect.x);
            }
        }

        let (left, _, beside) = self.columns(grid);
        let title = match (&self.error, &self.screen) {
            (Some(error), _) => error.as_str(),
            (None, Screen::Choose(_)) if self.back.is_some() => tr("Choose an image"),
            (None, Screen::Choose(_)) => tr("What do you want here?"),
            (None, Screen::Edit(form)) => form.title(),
        };
        let left = if self.cards(grid).is_some() { grid.margin_x } else { left };
        let left = left.saturating_sub(PADDING);
        let header = Rect { x: left, y: MARGIN, width: buttons_left.saturating_sub(left), height: 40 };
        let color = if self.error.is_some() { RED } else { WHITE };
        fonts.left(&mut image, &header, title, color);

        if let (Some(x), Screen::Edit(form)) = (beside, &self.screen) {
            if let Some(picture) = edited.or_else(|| form.picture()) {
                image.paste(&picture, x, TOP);
                let label = Rect { x, y: TOP + TILE_HEIGHT + 4, width: picture.width, height: 24 };
                let line = fonts.small.centered(form.caption(), label.width, label.height, GRAY, BLACK);
                image.paste(&line, label.x, label.y);
            }
        }
        let bottom = targets.iter().map(|(_, rect)| rect.y + rect.height).max().unwrap_or(0);
        if has_keys && bottom + HINT_HEIGHT <= grid.height {
            let hint = match &self.screen {
                Screen::Choose(_) if self.back.is_some() => self.back.as_ref().map_or("", |back| &back.hint),
                Screen::Choose(_) => tr("Arrows: move   Enter: add   Esc: back"),
                Screen::Edit(_) => tr("Up and down: move   Left and right: change   Esc: back"),
            };
            let line = fonts.small.cut(hint, grid.width);
            let line = fonts.small.centered(&line, grid.width, HINT_HEIGHT, GRAY, BLACK);
            image.paste(&line, 0, grid.height - HINT_HEIGHT);
        }
        image
    }

    /// The tile itself, with its name below; only the name if there is no room.
    fn draw_choice(
        &self,
        image: &mut Image,
        fonts: &Fonts,
        rect: &Rect,
        i: usize,
        choice: &Choice,
        preview: Option<&Image>,
    ) {
        let name = match choice {
            Choice::Image(None) => tr("None").into(),
            Choice::Image(Some(name)) => name.strip_prefix(ICON).unwrap_or(name).to_string(),
            Choice::Size => tr("More or fewer places").into(),
            Choice::Show(_, name) => name.clone(),
            Choice::New(definition) => format!("+ {}", definition.title),
        };
        let name = fonts.medium.clean(&name);
        let has_focus = i == self.focus;
        let border = if has_focus { ORANGE } else { BORDER };
        let color = if has_focus { WHITE } else { TEXT };
        fill(image, rect, if has_focus { GROUND } else { BACKGROUND });
        if rect.height < TILE_HEIGHT {
            fonts.left(image, rect, &name, color);
            frame(image, rect, 2, border);
            return;
        }
        if let Some(preview) = preview {
            image.paste(preview, rect.x, rect.y);
        }
        let label = Rect { y: rect.y + TILE_HEIGHT, height: rect.height - TILE_HEIGHT, ..*rect };
        fill(image, &label, if has_focus { GROUND } else { BACKGROUND });
        let name = fonts.small.cut(&name, label.width - 8);
        let line = fonts.small.centered(&name, label.width, label.height, color, CLEAR);
        image.paste(&line, label.x, label.y);
        frame(image, rect, if has_focus { 4 } else { 1 }, border);
    }

    fn draw_row(&self, image: &mut Image, fonts: &Fonts, rect: &Rect, i: usize) {
        let Screen::Edit(editor) = &self.screen else { return };
        let has_focus = i == self.focus;
        let control = editor.control(i);
        let value = value_rect(rect);
        match &control {
            Control::Save(is_ready) => {
                let color = if *is_ready { GREEN } else { GROUND };
                fill(image, rect, color);
                fonts.center(image, rect, &editor.name(i), if *is_ready { BLACK } else { GRAY });
            }
            Control::Button => {
                fill(image, rect, GROUND);
                fonts.center(image, rect, &editor.name(i), WHITE);
            }
            Control::Delete(is_sure) => {
                fill(image, rect, if *is_sure { RED } else { BLACK });
                fonts.center(image, rect, &editor.name(i), if *is_sure { WHITE } else { RED });
            }
            _ => {
                let name = Rect { width: value.x - rect.x, ..*rect };
                fill(image, rect, BACKGROUND);
                fonts.left(image, &name, &editor.name(i), if has_focus { WHITE } else { TEXT });
            }
        }
        let parts = super::inside_row(i, &control, &value);
        match &control {
            Control::Text { value: text, example } => {
                let field = inset(&value, 6);
                fill(image, &field, EMPTY);
                let width = field.width.saturating_sub(2 * PADDING);
                if text.is_empty() && !has_focus {
                    fonts.left(image, &field, example, GRAY);
                } else {
                    let text = visible_end(&fonts.medium, text, width, has_focus);
                    let line = fonts.medium.line(&text, field.height, WHITE, CLEAR);
                    image.paste(&line, field.x + PADDING, field.y);
                }
            }
            Control::Stepper(text) => {
                fonts.center(image, &value, text, WHITE);
                for ((target, part), sign) in parts.iter().zip(["-", "+"]) {
                    draw_button(image, fonts, &inset(part, 4), sign, WHITE, self.pressed == Some(*target));
                }
            }
            Control::Options(names, chosen) => {
                for (value, (_, part)) in parts.iter().enumerate() {
                    let part = inset(part, 4);
                    let is_chosen = value == *chosen;
                    fill(image, &part, if is_chosen { TEXT } else { GROUND });
                    fonts.center(image, &part, names[value], if is_chosen { BLACK } else { TEXT });
                }
            }
            Control::Image(name) => {
                let button = inset(&value, 4);
                fill(image, &button, GROUND);
                fonts.center(image, &button, &fonts.medium.clean(name), WHITE);
                let arrow = Rect {
                    x: button.x + button.width - 40.min(button.width),
                    width: 40.min(button.width),
                    ..button
                };
                fonts.center(image, &arrow, ">", GRAY);
            }
            Control::Colors(chosen) => {
                for (value, (_, part)) in parts.iter().enumerate() {
                    fill(image, &inset(part, 8), COLORS[value].1);
                    if value == *chosen {
                        frame(image, &inset(part, 2), 3, WHITE);
                    }
                }
            }
            Control::Save(_) | Control::Delete(_) | Control::Button => {}
        }
        if has_focus {
            frame(image, rect, 2, if matches!(control, Control::Save(_)) { WHITE } else { ORANGE });
        } else if matches!(control, Control::Delete(_)) {
            frame(image, rect, 1, RED);
        }
    }
}

fn fill(image: &mut Image, rect: &Rect, color: Pixel) {
    image.rect(rect.x as i32, rect.y as i32, rect.width as i32, rect.height as i32, color);
}

fn frame(image: &mut Image, rect: &Rect, thickness: i32, color: Pixel) {
    image.frame(rect.x as i32, rect.y as i32, rect.width as i32, rect.height as i32, thickness, color);
}

fn inset(rect: &Rect, by: usize) -> Rect {
    Rect {
        x: rect.x + by,
        y: rect.y + by,
        width: rect.width.saturating_sub(2 * by),
        height: rect.height.saturating_sub(2 * by),
    }
}

fn draw_button(image: &mut Image, fonts: &Fonts, rect: &Rect, text: &str, color: Pixel, is_pressed: bool) {
    fill(image, rect, if is_pressed { GRAY } else { GROUND });
    fonts.center(image, rect, text, color);
}

/// The end of a text that is being written, with a cursor.
fn visible_end(font: &Font, text: &str, width: usize, has_cursor: bool) -> String {
    let known = |letter: char| if font.has(letter) { letter } else { '?' };
    let mut text: String = text.chars().map(known).chain(has_cursor.then_some('_')).collect();
    while font.text_width(&text) > width && !text.is_empty() {
        text.remove(0);
    }
    text
}

/// A square button with an X.
pub fn draw_cross(image: &mut Image, x: usize, y: usize, size: usize) {
    let (left, top, side) = (x as i32, y as i32, size as i32);
    image.rect(left, top, side, side, RED);
    for i in 0..side - 24 {
        image.rect(left + 10 + i, top + 12 + i, 5, 2, WHITE);
        image.rect(left + 10 + i, top + side - 13 - i, 5, 2, WHITE);
    }
}

/// A square button with a pencil.
pub fn draw_pencil(image: &mut Image, x: usize, y: usize, size: usize) {
    let (left, top, side) = (x as i32, y as i32, size as i32);
    image.rect(left, top, side, side, ORANGE);
    for i in 0..side - 24 {
        image.rect(left + 11 + i, top + side - 16 - i, 7, 4, WHITE);
    }
    image.rect(left + 9, top + side - 13, 5, 5, WHITE);
}

/// In the middle of an empty place: it can be touched.
pub fn draw_plus(image: &mut Image) {
    const LENGTH: i32 = 30;
    const THICK: i32 = 6;
    let (x, y) = (image.width as i32 / 2, image.height as i32 / 2);
    image.rect(x - LENGTH / 2, y - THICK / 2, LENGTH, THICK, GROUND);
    image.rect(x - THICK / 2, y - LENGTH / 2, THICK, LENGTH, GROUND);
}

/// A square button with a small grid.
pub fn draw_grid(image: &mut Image, x: usize, y: usize, size: usize) {
    let (left, top, side) = (x as i32, y as i32, size as i32);
    image.rect(left, top, side, side, GRAY);
    let cell = (side - 24) / 2;
    for (column, row) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
        image.rect(left + 10 + column * (cell + 4), top + 10 + row * (cell + 4), cell, cell, WHITE);
    }
}
