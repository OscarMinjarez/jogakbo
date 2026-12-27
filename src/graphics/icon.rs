//! The icons of the smooth themes: those of Phosphor, as the letters of a font (see fonts/icons.sh).
use super::{theme, Image, Pixel, CLEAR};
use ab_glyph::{point, Font, FontRef, PxScale};

const FILE: &[u8] = include_bytes!("../../fonts/icons.ttf");

const ICONS: [(&str, char); 28] = [
    ("rocket", '\u{e3fe}'),
    ("star", '\u{e46a}'),
    ("heart", '\u{e2a8}'),
    ("home", '\u{e2c2}'),
    ("power", '\u{e3da}'),
    ("lamp", '\u{e2dc}'),
    ("lock", '\u{e2fa}'),
    ("terminal", '\u{eae8}'),
    ("folder", '\u{e24a}'),
    ("palette", '\u{e6c8}'),
    ("globe", '\u{e28c}'),
    ("camera", '\u{e10e}'),
    ("game", '\u{e26e}'),
    ("music", '\u{e340}'),
    ("play", '\u{e3d0}'),
    ("code", '\u{e1bc}'),
    ("gear", '\u{e270}'),
    ("speaker", '\u{e44a}'),
    ("mic", '\u{e326}'),
    ("drop", '\u{e210}'),
    ("bell", '\u{e0ce}'),
    ("muted", '\u{e328}'),
    ("envelope", '\u{e218}'),
    ("whatsapp", '\u{e5d0}'),
    ("discord", '\u{e61a}'),
    ("sun", '\u{e472}'),
    ("moon", '\u{e330}'),
    ("lightning", '\u{e2de}'),
];

/// A square with one of them. None if the theme is made of pixels: then each one draws its own.
pub fn icon(name: &str, side: usize, color: Pixel) -> Option<Image> {
    let (_, letter) = ICONS.iter().find(|(known, _)| *known == name).filter(|_| theme().is_smooth)?;
    let font = FontRef::try_from_slice(FILE).ok()?;
    let units = font.units_per_em()?;
    let scale = PxScale::from(side as f32 * font.height_unscaled() / units);
    let baseline = side as f32 * font.ascent_unscaled() / font.height_unscaled();
    let glyph = font.glyph_id(*letter).with_scale_and_position(scale, point(0.0, baseline));
    let outline = font.outline_glyph(glyph)?;
    let (left, top) = (outline.px_bounds().min.x as i32, outline.px_bounds().min.y as i32);
    let mut image = Image::new(side, side, CLEAR);
    outline.draw(|x, y, covered| {
        let (x, y) = (x as i32 + left, y as i32 + top);
        let opacity = (covered.clamp(0.0, 1.0) * 255.0).round() as u32;
        if opacity > 0 && (0..side as i32).contains(&x) && (0..side as i32).contains(&y) {
            image.pixels[y as usize * side + x as usize] = color & 0xff_ffff | opacity << 24;
        }
    });
    Some(image)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graphics::theme::{self, Themes};
    use crate::graphics::RED;

    #[test]
    fn all_of_them_are_whole() {
        assert!(icon("mic", 96, RED).is_none());
        let smooth = Themes::new(std::path::Path::new("/nonexistent")).find("smooth");
        theme::with(smooth, || {
            for (name, _) in ICONS {
                let image = icon(name, 96, RED).unwrap();
                assert!(image.pixels.contains(&RED), "{name}");
                // nothing is cut: there is always some space around
                let is_empty = |at: usize| image.row(0)[at] == CLEAR && image.row(95)[at] == CLEAR;
                assert!((0..96).all(is_empty), "{name}");
            }
            for (name, _) in crate::tiles::custom::ICONS {
                assert!(icon(name, 96, RED).is_some(), "{name}");
            }
        });
    }
}
