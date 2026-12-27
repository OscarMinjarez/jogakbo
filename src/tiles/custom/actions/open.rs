//! Opens a page, a file or a program.
use super::{Effect, Start};
use crate::lang::tr;
use crate::tiles::custom::kit::{Action, Args};
use crate::tiles::custom::setting::Setting;

pub struct Open;

impl Action for Open {
    fn id(&self) -> &str {
        "open"
    }

    fn title(&self) -> String {
        tr("Open").into()
    }

    fn icon(&self) -> String {
        "icon globe".into()
    }

    fn settings(&self) -> Vec<Setting> {
        vec![Setting::text("what", tr("What to open"), "https://github.com").required()]
    }

    fn effect(&self, values: &Args) -> Effect {
        Effect::Start(Start::Open(values.get("what").into()))
    }
}
