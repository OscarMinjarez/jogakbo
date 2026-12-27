//! Controls what is playing.
use super::Effect;
use crate::lang::tr;
use crate::tiles::custom::kit::{Action, Args};
use crate::tiles::custom::setting::Setting;

const WHAT: [&str; 3] = ["play", "next", "previous"];

pub struct Media;

impl Action for Media {
    fn id(&self) -> &str {
        "music"
    }

    fn title(&self) -> String {
        tr("Music").into()
    }

    fn icon(&self) -> String {
        "icon music".into()
    }

    fn settings(&self) -> Vec<Setting> {
        let values = [(WHAT[0], tr("Pause")), (WHAT[1], tr("Next")), (WHAT[2], tr("Previous"))];
        vec![Setting::choice("what", tr("Music"), &values)]
    }

    fn effect(&self, values: &Args) -> Effect {
        let what = values.get("what");
        Effect::Media(WHAT.into_iter().find(|known| *known == what).unwrap_or(WHAT[0]))
    }
}
