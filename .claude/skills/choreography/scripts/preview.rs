
/// Temporary: added by compare.sh, which takes it away when it ends.
#[test]
fn choreography_preview() {
    use super::super::music::{Mouth, Part, Signature};
    use super::Company;
    let text = |name: &str| std::env::var(name).unwrap();
    let number = |name: &str| text(name).parse::<f64>().unwrap();
    let signature = Signature::new(&text("JG_TITLE"), &text("JG_ARTIST")).expect("that song is not in SONGS");
    let (first, seconds_per_beat) = (number("JG_FIRST"), 60.0 / number("JG_BPM"));
    let (from, count, every) = (number("JG_FROM"), number("JG_COUNT") as usize, number("JG_EVERY"));
    let company = if text("JG_CATS") == "1" { Company::Alone } else { Company::Group };
    let (pet, span) = (Pet::new(&Config::default()), Span::new(2, 1));
    let mut sheet = Image::new(span.width(), count * span.height(), BLACK);
    for i in 0..count {
        let beats = (from + i as f64 * every) / 2.0;
        let at = first + beats * seconds_per_beat;
        let outside = Outside {
            kind: Kind::Clear,
            is_day: true,
            season: Season::Summer,
            holiday: None,
            has_garden: true,
        };
        let voice = Voice::Singing(Mouth::Small);
        let moment = Moment { beats, seconds_per_beat, voice, line: 3, ..Moment::default() };
        let performance = Performance {
            signature: Some((signature, Part::At(at))),
            company,
            ..Performance::usual(moment, Some(signature.style()), PINK)
        };
        let mut scene = Scene::new(span, 0, outside);
        scene.dance(0, &performance);
        sheet.paste(&scene.into_tile(span, &pet.font, &format!("{beats:.1}")), 0, i * span.height());
    }
    std::fs::write(text("JG_OUT"), sheet.png()).unwrap();
}
