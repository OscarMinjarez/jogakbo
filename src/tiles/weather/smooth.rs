//! The sky of the smooth themes: the same scenes as in sky.rs, made with icons and round shapes.
use super::sky::{sky_color, CLOUD, DARK_CLOUD, DROP, MOON, SKY_HEIGHT, SMILE, SUN};
use super::Kind;
use crate::graphics::{icon, Image, Pixel, ART_WIDTH, GRAY, TEXT, WHITE, YELLOW};

/// Measures in the units of the pixel drawings, each one as big as scale.
struct Scene {
    image: Image,
    scale: f64,
    left: f64,
    top: f64,
}

/// size: in pixels. poked: steps since it was touched.
pub fn draw(
    kind: Kind,
    is_day: bool,
    step: i32,
    poked: Option<i32>,
    (width, height): (usize, usize),
    scale: usize,
) -> Image {
    let step = poked.map_or(step, |poked| step + poked * 3);
    let jump = poked.map_or(0.0, |poked| [0.0, 1.0, 2.0, 1.0][poked as usize % 4]);
    let middle = |space: usize, art: usize| (space as f64 - (art * scale) as f64) / 2.0;
    let mut scene = Scene {
        image: Image::new(width, height, sky_color(kind, is_day)),
        scale: scale as f64,
        left: middle(width, ART_WIDTH),
        top: middle(height, SKY_HEIGHT),
    };
    if kind.shows_sun() && !is_day {
        scene.stars(step);
    }
    let sway = 1.5 * (step as f64 * 0.12).sin();
    match kind {
        Kind::Clear => scene.sun_or_moon(28.0, 16.5 - jump, 30.0, is_day, step, poked.is_some()),
        Kind::Partly => {
            scene.sun_or_moon(37.0, 12.0 - jump, 23.0, is_day, step, false);
            scene.cloud(23.0 + sway, 20.0, 27.0, CLOUD);
        }
        Kind::Cloudy => {
            scene.cloud(38.0 - sway, 11.0 - jump, 25.0, DARK_CLOUD);
            scene.cloud(23.0 + sway, 19.0, 32.0, CLOUD);
        }
        Kind::Fog => {
            scene.cloud(28.0, 11.0 - jump, 27.0, DARK_CLOUD);
            scene.mist(step);
        }
        Kind::Snow => {
            scene.snow(step);
            scene.cloud(28.0, 11.5 - jump, 29.0, CLOUD);
        }
        Kind::Drizzle => {
            scene.drops(step, 4, 6.0, 2.5);
            scene.cloud(28.0 + sway, 11.5 - jump, 29.0, DARK_CLOUD);
        }
        Kind::Rain | Kind::Storm => {
            scene.drops(step, 6, 4.0, 4.5);
            scene.cloud(28.0, 11.5 - jump, 29.0, DARK_CLOUD);
            let flashes = matches!(step % 14, 0 | 1 | 3);
            if kind == Kind::Storm {
                // it is always there, so that it is not taken for rain
                scene.icon("lightning", 28.0, 22.5, 17.0, if flashes { WHITE } else { YELLOW });
            }
        }
    }
    scene.image
}

impl Scene {
    fn x(&self, x: f64) -> i32 {
        (self.left + x * self.scale).round() as i32
    }

    fn y(&self, y: f64) -> i32 {
        (self.top + y * self.scale).round() as i32
    }

    fn length(&self, length: f64) -> i32 {
        ((length * self.scale).round() as i32).max(1)
    }

    /// x, y: its center.
    fn icon(&mut self, name: &str, x: f64, y: f64, side: f64, color: Pixel) {
        let Some(icon) = icon(name, self.length(side) as usize, color) else { return };
        let (x, y) = (self.x(x - side / 2.0).max(0), self.y(y - side / 2.0).max(0));
        self.image.paste(&icon, x as usize, y as usize);
    }

    fn pill(&mut self, x: f64, y: f64, width: f64, height: f64, color: Pixel) {
        let (width, height) = (self.length(width), self.length(height));
        self.image.pill(self.x(x), self.y(y), width, height, color);
    }

    /// x, y: its center.
    fn disc(&mut self, x: f64, y: f64, size: f64, color: Pixel) {
        self.pill(x - size / 2.0, y - size / 2.0, size, size, color);
    }

    /// Two circles on a round base. x, y: its center.
    fn cloud(&mut self, x: f64, y: f64, width: f64, color: Pixel) {
        self.pill(x - width / 2.0, y - width * 0.06, width, width * 0.36, color);
        self.disc(x - width * 0.18, y - width * 0.02, width * 0.38, color);
        self.disc(x + width * 0.1, y - width * 0.05, width * 0.54, color);
    }

    /// When it is touched, the sun smiles.
    fn sun_or_moon(&mut self, x: f64, y: f64, side: f64, is_day: bool, step: i32, smiles: bool) {
        if !is_day {
            return self.icon("moon", x, y, side * 0.85, MOON);
        }
        let side = side + (step as f64 * 0.3).sin() * side / 30.0;
        self.icon("sun", x, y, side, SUN);
        if smiles {
            // what is left of a circle under another one
            self.disc(x, y + 1.6, 6.0, SMILE);
            self.disc(x, y + 0.4, 6.4, SUN);
            self.pill(x - 3.0, y - 2.5, 1.3, 2.3, SMILE);
            self.pill(x + 1.7, y - 2.5, 1.3, 2.3, SMILE);
        }
    }

    fn stars(&mut self, step: i32) {
        const STARS: [(f64, f64); 7] =
            [(6.0, 6.0), (13.0, 21.0), (46.0, 5.0), (51.0, 20.0), (43.0, 29.0), (7.0, 29.0), (20.0, 3.0)];
        for (i, (x, y)) in STARS.into_iter().enumerate() {
            let color = if (step / 4 + i as i32) % 5 == 0 { GRAY } else { TEXT };
            self.pill(x, y, 1.0, 1.0, color);
        }
    }

    fn mist(&mut self, step: i32) {
        for i in 0..3 {
            let sway = 2.0 * (step as f64 * 0.15 + i as f64 * 1.6).sin();
            let (inside, color) = if i == 1 { (4.0, CLOUD) } else { (0.0, DARK_CLOUD) };
            self.pill(10.0 + inside + sway, 21.5 + i as f64 * 4.0, 36.0 - 2.0 * inside, 2.0, color);
        }
    }

    fn snow(&mut self, step: i32) {
        for i in 0..6 {
            let sway = (step as f64 * 0.3 + i as f64).sin() * 0.7;
            let fall = (step + i * 14) % 32;
            self.disc(16.0 + i as f64 * 4.8 + sway, 17.0 + fall as f64 / 2.0, 2.0, WHITE);
        }
    }

    fn drops(&mut self, step: i32, count: i32, space: f64, length: f64) {
        let left = 28.0 - (count - 1) as f64 * space / 2.0;
        for i in 0..count {
            let fall = (step * 2 + i * 7) % 16;
            self.pill(left - 0.6 + i as f64 * space, 17.0 + fall as f64, 1.2, length, DROP);
        }
    }
}

#[test]
fn every_sky_fits_and_moves() {
    use crate::graphics::theme::{self, Themes};
    let smooth = Themes::new(std::path::Path::new("/nonexistent")).find("smooth");
    theme::with(smooth, || {
        let kinds = [
            Kind::Clear,
            Kind::Partly,
            Kind::Cloudy,
            Kind::Fog,
            Kind::Drizzle,
            Kind::Rain,
            Kind::Storm,
            Kind::Snow,
        ];
        for kind in kinds {
            for poked in [None, Some(2)] {
                let sky = |step| draw(kind, true, step, poked, (168, 99), 3).pixels;
                assert!((1..20).any(|step| sky(step) != sky(0)), "{kind:?}");
            }
        }
    });
}
