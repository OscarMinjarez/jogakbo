//! The names that Apple Music gives to the genres.
use super::Style;

/// The first one that is part of the name: the most particular ones go first.
const GENRES: &[(&str, Style)] = &[
    ("christmas", Style::Christmas),
    ("holiday", Style::Christmas),
    ("navidad", Style::Christmas),
    ("k-pop", Style::Kpop),
    ("korean", Style::Kpop),
    ("j-pop", Style::Jpop),
    ("anime", Style::Jpop),
    ("punk", Style::Punk),
    ("children", Style::Kids),
    ("kids", Style::Kids),
    ("infantil", Style::Kids),
    ("lo-fi", Style::Lofi),
    ("lofi", Style::Lofi),
    ("trot", Style::Trot),
    ("bollywood", Style::Bollywood),
    ("bhangra", Style::Bollywood),
    ("indian", Style::Bollywood),
    ("flamenco", Style::Flamenco),
    ("tango", Style::Tango),
    ("samba", Style::Samba),
    ("brazil", Style::Samba),
    ("sertanejo", Style::Samba),
    ("pagode", Style::Samba),
    ("forró", Style::Samba),
    ("axé", Style::Samba),
    ("salsa", Style::Salsa),
    ("bachata", Style::Bachata),
    ("merengue", Style::Merengue),
    ("norteño", Style::Norteno),
    ("tejano", Style::Norteno),
    ("metal", Style::Metal),
    ("hard rock", Style::Metal),
    ("hip-hop", Style::HipHop),
    ("urbano", Style::Reggaeton),
    ("reggaeton", Style::Reggaeton),
    ("reggae", Style::Reggae),
    ("ska", Style::Reggae),
    ("tropical", Style::Tropical),
    ("cumbia", Style::Tropical),
    ("mariachi", Style::Mariachi),
    ("ranchera", Style::Mariachi),
    ("mexican", Style::Banda),
    ("boleros", Style::Ballad),
    ("disco", Style::Disco),
    ("funk", Style::Funk),
    ("r&b", Style::Soul),
    ("soul", Style::Soul),
    ("gospel", Style::Soul),
    ("jazz", Style::Jazz),
    ("blues", Style::Blues),
    ("swing", Style::Jazz),
    ("classical", Style::Classical),
    ("clásica", Style::Classical),
    ("opera", Style::Classical),
    ("rock", Style::Rock),
    ("alternative", Style::Rock),
    ("grunge", Style::Rock),
    ("electr", Style::Electronic),
    ("dance", Style::Electronic),
    ("house", Style::Electronic),
    ("techno", Style::Electronic),
    ("trance", Style::Electronic),
    ("country", Style::Country),
    ("bluegrass", Style::Country),
    ("folk", Style::Country),
    ("singer/songwriter", Style::Ballad),
    ("pop", Style::Pop),
    ("latin", Style::Tropical),
];

/// None if it says nothing about how to dance it, such as "Soundtrack".
pub fn style(genre: &str) -> Option<Style> {
    let genre = genre.to_lowercase();
    GENRES.iter().find(|(name, _)| genre.contains(name)).map(|(_, style)| *style)
}

#[test]
fn particular_ones_first() {
    for (genre, expected) in [
        ("K-Pop", Some(Style::Kpop)),
        ("Pop Latino", Some(Style::Pop)),
        ("Urbano latino", Some(Style::Reggaeton)),
        ("Música Mexicana", Some(Style::Banda)),
        ("Baladas y Boleros", Some(Style::Ballad)),
        ("Rock y Alternativo", Some(Style::Rock)),
        ("Hip-Hop/Rap", Some(Style::HipHop)),
        ("Latin", Some(Style::Tropical)),
        ("Salsa y Tropical", Some(Style::Salsa)),
        ("Children's Music", Some(Style::Kids)),
        ("Baile Funk", Some(Style::Funk)),
        ("R&B/Soul", Some(Style::Soul)),
        ("Soundtrack", None),
    ] {
        assert_eq!(style(genre), expected, "{genre}");
    }
}
