//! What is worth looking at the dock for, even if its screen was off.
use super::Dock;

/// What there is now, to compare it with what there was.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
#[derive(Clone, PartialEq, Debug, Default)]
pub struct News {
    /// Title and artist, while it plays.
    song: Option<(String, String)>,
    /// Its app, who sent it and how many there are.
    message: Option<(&'static str, String, u64)>,
    /// What the AI is doing.
    state: &'static str,
}

#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
impl News {
    /// Another song, a new message, or an AI that has finished or needs the person.
    pub fn is_worth_seeing(&self, before: &News) -> bool {
        let has_song = self.song.is_some() && self.song != before.song;
        let has_message = self.message.as_ref().is_some_and(|(app, sender, count)| {
            let is_known = |(old_app, old_sender, old_count): &(&str, String, u64)| {
                old_app == app && old_sender == sender && old_count >= count
            };
            !before.message.as_ref().is_some_and(is_known)
        });
        let is_important = matches!(self.state, "waiting" | "done" | "error");
        has_song || has_message || is_important && self.state != before.state
    }
}

#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
impl Dock {
    pub fn news(&self) -> News {
        News {
            song: self.music.song_playing(),
            message: self.messages.latest(),
            state: self.activity.as_ref().map_or("", |activity| activity.state.name()),
        }
    }
}

#[test]
fn what_is_worth_seeing() {
    let song = |title: &str| News { song: Some((title.into(), String::new())), ..News::default() };
    assert!(song("a").is_worth_seeing(&News::default()) && song("b").is_worth_seeing(&song("a")));
    assert!(!song("a").is_worth_seeing(&song("a")) && !News::default().is_worth_seeing(&song("a")));

    let message = |count| News { message: Some(("whatsapp", "Ana".into(), count)), ..News::default() };
    assert!(message(1).is_worth_seeing(&News::default()) && message(2).is_worth_seeing(&message(1)));
    assert!(!message(1).is_worth_seeing(&message(2)) && !News::default().is_worth_seeing(&message(1)));

    let state = |state| News { state, ..News::default() };
    assert!(state("waiting").is_worth_seeing(&state("running")));
    assert!(!state("running").is_worth_seeing(&state("waiting")));
}
