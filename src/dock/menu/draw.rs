//! How the menu looks.
use super::form::Control;
use super::{value_rect, Choice, Look, Menu, Screen, Target, HINT_HEIGHT, MARGIN, TOP};
use crate::dock::canvas::Rect;
use crate::graphics::theme::{parse_color, COLOR_NAMES};
use crate::graphics::{font, theme, Font, Grid, Image, Pixel, CLEAR, TILE_HEIGHT};
use crate::lang::{fill as fill_text, tr};
use std::rc::Rc;

const PADDING: usize = 12;

pub struct Fonts {
    pub small: Rc<Font>,
    pub medium: Rc<Font>,
}

impl Fonts {
    /// The text in the middle of a rectangle, with the largest letters that fit.
    pub fn center(&self, image: &mut Image, rect: &Rect, text: &str, color: Pixel) {
        let width = rect.width.saturating_sub(8);
        let font = if self.medium.text_width(text) <= width { &self.medium } else { &self.small };
        let line = font.line(&font.cut(text, width), rect.height, color, CLEAR);
        image.paste(&line, rect.x + (rect.width - line.width.min(rect.width)) / 2, rect.y);
    }

    /// The same from the left.
    pub fn left(&self, image: &mut Image, rect: &Rect, text: &str, color: Pixel) {
        let width = rect.width.saturating_sub(2 * PADDING);
        let font = if self.medium.text_width(text) <= width { &self.medium } else { &self.small };
        image.paste(&font.line(&font.cut(text, width), rect.height, color, CLEAR), rect.x + PADDING, rect.y);
    }
}

impl Menu {
    /// previews: the tiles of the choices that are seen. edited: the one whose options are open.
    pub fn draw(&self, grid: &Grid, previews: Vec<Image>, edited: Option<Image>, has_keys: bool) -> Image {
        let fonts = Fonts { small: font::small(), medium: font::medium() };
        let mut image = Image::new(grid.width, grid.height, theme().page);
        let targets = self.targets(grid);
        let page = self.page(grid);
        let mut buttons_left = grid.width;
        for (target, rect) in &targets {
            let is_pressed = self.pressed == Some(*target);
            match target {
                Target::Close => draw_cross(&mut image, rect.x, rect.y, rect.width),
                Target::NextPage => draw_button(&mut image, &fonts, rect, ">", theme().bright, is_pressed),
                Target::PreviousPage => {
                    draw_button(&mut image, &fonts, rect, "<", theme().bright, is_pressed)
                }
                Target::Item(i) => match &self.screen {
                    Screen::Choose(_, choices) => {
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
            (Some(error), _) => error.clone(),
            (None, Screen::Choose(title, _)) => title.to_string(),
            (None, Screen::Edit(form)) => form.title(),
        };
        let left = if self.cards(grid).is_some() { grid.margin_x } else { left };
        let left = left.saturating_sub(PADDING);
        let header = Rect { x: left, y: MARGIN, width: buttons_left.saturating_sub(left), height: 40 };
        let color = if self.error.is_some() { theme().red } else { theme().bright };
        fonts.left(&mut image, &header, &title, color);

        if let (Some(x), Screen::Edit(form)) = (beside, &self.screen) {
            if let Some(picture) = edited.or_else(|| form.picture()) {
                image.paste(&picture, x, TOP);
                let label = Rect { x, y: TOP + TILE_HEIGHT + 4, width: picture.width, height: 24 };
                let line = fonts.small.centered(
                    form.caption(),
                    label.width,
                    label.height,
                    theme().gray,
                    theme().page,
                );
                image.paste(&line, label.x, label.y);
            }
        }
        let bottom = targets.iter().map(|(_, rect)| rect.y + rect.height).max().unwrap_or(0);
        if has_keys && bottom + HINT_HEIGHT <= grid.height {
            let hint = match &self.screen {
                Screen::Choose(..) if self.back.as_ref().is_some_and(|back| !back.hint.is_empty()) => {
                    self.back.as_ref().map_or("", |back| &back.hint)
                }
                // from the gallery of an empty place, what is chosen is added
                Screen::Choose(..) if self.cell.is_some() && self.back.is_none() => {
                    tr("Arrows: move   Enter: add   Esc: back")
                }
                Screen::Choose(..) => tr("Arrows: move   Enter: choose   Esc: back"),
                Screen::Edit(_) => tr("Up and down: move   Left and right: change   Esc: back"),
            };
            let line = fonts.small.cut(hint, grid.width);
            let line = fonts.small.centered(&line, grid.width, HINT_HEIGHT, theme().gray, theme().page);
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
            Choice::Value(card) | Choice::Theme(card) => card.label.clone(),
            Choice::Dock => tr("Size and theme").into(),
            Choice::Show(_, name) => name.clone(),
            Choice::New(_, name) => format!("+ {name}"),
            Choice::EditTheme(name) => fill_text("Change {}", &[name]),
            Choice::NewTheme => format!("+ {}", tr("New theme")),
        };
        let name = fonts.medium.clean(&name);
        let has_focus = i == self.focus;
        let border = if has_focus { theme().accent } else { theme().border };
        let color = if has_focus { theme().bright } else { theme().text };
        fill(image, rect, if has_focus { theme().ground } else { theme().background });
        if rect.height < TILE_HEIGHT {
            fonts.left(image, rect, &name, color);
            outline(image, rect, 2, border);
            return;
        }
        let mut card = Image::new(rect.width, rect.height, theme().background);
        let whole = Rect { x: 0, y: 0, ..*rect };
        if let Some(preview) = preview {
            card.paste(preview, 0, 0);
        }
        // a card with nothing to see says it with a line
        if matches!(choice, Choice::Value(card) if card.look == Look::Nothing) {
            let (x, y) = (rect.width / 2, TILE_HEIGHT / 2);
            card.pill(x as i32 - 20, y as i32 - 3, 40, 6, theme().gray);
        }
        let (top, height) = (TILE_HEIGHT, rect.height - TILE_HEIGHT);
        let ground = if has_focus { theme().ground } else { theme().background };
        let name = fonts.small.cut(&name, rect.width - 8);
        card.paste(&fonts.small.centered(&name, rect.width, height, color, ground), 0, top);
        card.round(radius(&whole) as usize, theme().page);
        outline(&mut card, &whole, if has_focus { 4 } else { 1 }, border);
        image.paste(&card, rect.x, rect.y);
    }

    fn draw_row(&self, image: &mut Image, fonts: &Fonts, rect: &Rect, i: usize) {
        let Screen::Edit(editor) = &self.screen else { return };
        let has_focus = i == self.focus;
        let control = editor.control(i);
        let value = value_rect(rect);
        match &control {
            Control::Save(is_ready) => {
                let color = if *is_ready { theme().green } else { theme().ground };
                fill(image, rect, color);
                fonts.center(
                    image,
                    rect,
                    &editor.name(i),
                    if *is_ready { theme().page } else { theme().gray },
                );
            }
            Control::Button => {
                fill(image, rect, theme().ground);
                fonts.center(image, rect, &editor.name(i), theme().bright);
            }
            Control::Delete(is_sure) => {
                fill(image, rect, if *is_sure { theme().red } else { theme().page });
                fonts.center(
                    image,
                    rect,
                    &editor.name(i),
                    if *is_sure { theme().bright } else { theme().red },
                );
            }
            _ => {
                let name = Rect { width: value.x - rect.x, ..*rect };
                fill(image, rect, theme().background);
                fonts.left(
                    image,
                    &name,
                    &editor.name(i),
                    if has_focus { theme().bright } else { theme().text },
                );
            }
        }
        let parts = super::inside_row(i, &control, &value);
        match &control {
            Control::Text { value: text, example } => {
                let field = inset(&value, 6);
                fill(image, &field, theme().empty);
                let width = field.width.saturating_sub(2 * PADDING);
                if text.is_empty() && !has_focus {
                    fonts.left(image, &field, example, theme().gray);
                } else {
                    let text = visible_end(&fonts.medium, text, width, has_focus);
                    let line = fonts.medium.line(&text, field.height, theme().bright, CLEAR);
                    image.paste(&line, field.x + PADDING, field.y);
                }
            }
            Control::Stepper(text) => {
                fonts.center(image, &value, text, theme().bright);
                for ((target, part), sign) in parts.iter().zip(["-", "+"]) {
                    draw_button(
                        image,
                        fonts,
                        &inset(part, 4),
                        sign,
                        theme().bright,
                        self.pressed == Some(*target),
                    );
                }
            }
            Control::Tint(text) => {
                let middle = Rect { x: value.x + value.width / 4, width: value.width / 2, ..value };
                let (swatch, label) = (Rect { width: middle.width / 3, ..middle }, middle.width / 3);
                if let Some(color) = parse_color(text) {
                    fill(image, &inset(&swatch, 8), color);
                    outline(image, &inset(&swatch, 8), 1, theme().gray);
                }
                let label = Rect { x: middle.x + label, width: middle.width - label, ..middle };
                fonts.center(image, &label, text, theme().bright);
                for ((target, part), sign) in parts.iter().zip(["<", ">"]) {
                    draw_button(
                        image,
                        fonts,
                        &inset(part, 4),
                        sign,
                        theme().bright,
                        self.pressed == Some(*target),
                    );
                }
            }
            Control::Options(names, chosen) => {
                for (value, (_, part)) in parts.iter().enumerate() {
                    let part = inset(part, 4);
                    let is_chosen = Some(value) == *chosen;
                    fill(image, &part, if is_chosen { theme().text } else { theme().ground });
                    fonts.center(
                        image,
                        &part,
                        &names[value],
                        if is_chosen { theme().page } else { theme().text },
                    );
                }
            }
            Control::Choose(name) => {
                let button = inset(&value, 4);
                fill(image, &button, theme().ground);
                fonts.center(image, &button, &fonts.medium.clean(name), theme().bright);
                let arrow = Rect {
                    x: button.x + button.width - 40.min(button.width),
                    width: 40.min(button.width),
                    ..button
                };
                fonts.center(image, &arrow, ">", theme().gray);
            }
            Control::Colors(chosen) => {
                for (value, (_, part)) in parts.iter().enumerate() {
                    fill(image, &inset(part, 8), theme().color(COLOR_NAMES[value]).unwrap_or(theme().bright));
                    if Some(value) == *chosen {
                        outline(image, &inset(part, 2), 3, theme().bright);
                    }
                }
            }
            Control::Save(_) | Control::Delete(_) | Control::Button => {}
        }
        if has_focus {
            outline(
                image,
                rect,
                2,
                if matches!(control, Control::Save(_)) { theme().bright } else { theme().accent },
            );
        } else if matches!(control, Control::Delete(_)) {
            outline(image, rect, 1, theme().red);
        }
    }
}

/// The corners of the theme, but in proportion.
fn radius(rect: &Rect) -> i32 {
    (theme().corners.min(rect.height / 3).min(rect.width / 3)) as i32
}

pub fn fill(image: &mut Image, rect: &Rect, color: Pixel) {
    let (width, height) = (rect.width as i32, rect.height as i32);
    image.rounded(rect.x as i32, rect.y as i32, width, height, radius(rect), color);
}

fn outline(image: &mut Image, rect: &Rect, thickness: i32, color: Pixel) {
    let (width, height) = (rect.width as i32, rect.height as i32);
    image.ring((rect.x as i32, rect.y as i32), (width, height), radius(rect), thickness, color);
}

fn inset(rect: &Rect, by: usize) -> Rect {
    Rect {
        x: rect.x + by,
        y: rect.y + by,
        width: rect.width.saturating_sub(2 * by),
        height: rect.height.saturating_sub(2 * by),
    }
}

pub fn draw_button(
    image: &mut Image,
    fonts: &Fonts,
    rect: &Rect,
    text: &str,
    color: Pixel,
    is_pressed: bool,
) {
    fill(image, rect, if is_pressed { theme().gray } else { theme().ground });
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

/// The background of a small button.
fn badge(image: &mut Image, left: i32, top: i32, side: i32, color: Pixel) {
    let radius = if theme().corners > 0 { side / 2 } else { 0 };
    image.rounded(left, top, side, side, radius, color);
}

/// A button with an X.
pub fn draw_cross(image: &mut Image, x: usize, y: usize, size: usize) {
    let (left, top, side) = (x as i32, y as i32, size as i32);
    badge(image, left, top, side, theme().red);
    for i in 0..side - 24 {
        image.rect(left + 10 + i, top + 12 + i, 5, 2, theme().bright);
        image.rect(left + 10 + i, top + side - 13 - i, 5, 2, theme().bright);
    }
}

/// A button with a pencil.
pub fn draw_pencil(image: &mut Image, x: usize, y: usize, size: usize) {
    let (left, top, side) = (x as i32, y as i32, size as i32);
    badge(image, left, top, side, theme().accent);
    for i in 0..side - 24 {
        image.rect(left + 11 + i, top + side - 16 - i, 7, 4, theme().bright);
    }
    image.rect(left + 9, top + side - 13, 5, 5, theme().bright);
}

/// In the middle of an empty place: it can be touched.
pub fn draw_plus(image: &mut Image) {
    const LENGTH: i32 = 30;
    const THICK: i32 = 6;
    let (x, y) = (image.width as i32 / 2, image.height as i32 / 2);
    image.pill(x - LENGTH / 2, y - THICK / 2, LENGTH, THICK, theme().ground);
    image.pill(x - THICK / 2, y - LENGTH / 2, THICK, LENGTH, theme().ground);
}

/// A button with a small grid.
pub fn draw_grid(image: &mut Image, x: usize, y: usize, size: usize) {
    let (left, top, side) = (x as i32, y as i32, size as i32);
    badge(image, left, top, side, theme().gray);
    let cell = (side - 24) / 2;
    for (column, row) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
        image.rect(left + 10 + column * (cell + 4), top + 10 + row * (cell + 4), cell, cell, theme().bright);
    }
}
