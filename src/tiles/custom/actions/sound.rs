//! The volume and the microphone of the PC.
use super::{Change, Effect};
use crate::lang::tr;
use crate::tiles::custom::kit::{Action, Args};
use crate::tiles::custom::setting::Setting;

pub struct Volume;

impl Action for Volume {
    fn id(&self) -> &str {
        "volume"
    }

    fn title(&self) -> String {
        tr("Volume").into()
    }

    fn icon(&self) -> String {
        "icon speaker".into()
    }

    fn settings(&self) -> Vec<Setting> {
        let values = [("up", tr("Louder")), ("down", tr("Quieter")), ("mute", tr("Mute"))];
        vec![Setting::choice("what", tr("Volume"), &values)]
    }

    fn effect(&self, values: &Args) -> Effect {
        Effect::Volume(match values.get("what") {
            "down" => Change::Down,
            "mute" => Change::Mute,
            _ => Change::Up,
        })
    }
}

pub struct Microphone;

impl Action for Microphone {
    fn id(&self) -> &str {
        "mic"
    }

    fn title(&self) -> String {
        tr("Mute the mic").into()
    }

    fn icon(&self) -> String {
        "icon mic".into()
    }

    fn effect(&self, _: &Args) -> Effect {
        Effect::Microphone
    }
}
