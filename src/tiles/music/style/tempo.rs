//! How fast each style usually is, in beats per minute, for when the PC does not say it.
use super::Style;

pub const USUAL: f64 = 116.0;

impl Style {
    pub fn usual_tempo(self) -> f64 {
        match self {
            Style::Ballad | Style::Lofi => 78.0,
            Style::Classical | Style::Soul | Style::Blues => 88.0,
            Style::HipHop | Style::Reggae => 92.0,
            Style::Reggaeton | Style::Tropical | Style::Salsa => 96.0,
            Style::Showman | Style::Mariachi | Style::Tango | Style::Funk => 108.0,
            Style::Pop | Style::Kids | Style::Country | Style::Christmas | Style::Disco => 118.0,
            Style::Kpop | Style::KpopBoys | Style::KpopGirls | Style::Bollywood => 122.0,
            Style::Rock | Style::Jazz | Style::Corridos | Style::Flamenco => 126.0,
            Style::Electronic | Style::Bachata | Style::Trot | Style::Samba => 128.0,
            Style::Banda | Style::Norteno | Style::Jpop => 136.0,
            Style::Metal | Style::Merengue => 144.0,
            Style::Punk => 158.0,
        }
    }
}
