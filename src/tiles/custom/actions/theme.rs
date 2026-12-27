//! Changes how the dock looks.
use super::Effect;
use crate::lang::tr;
use crate::tiles::custom::kit::{Action, Args};
use crate::tiles::custom::setting::{Gallery, Setting};

pub struct ChangeTheme;

impl Action for ChangeTheme {
    fn id(&self) -> &str {
        "theme"
    }

    fn title(&self) -> String {
        tr("Theme").into()
    }

    fn icon(&self) -> String {
        "icon palette".into()
    }

    fn settings(&self) -> Vec<Setting> {
        vec![Setting::pick("name", tr("Theme"), Gallery::Themes, tr("The one that follows"))]
    }

    fn effect(&self, values: &Args) -> Effect {
        Effect::Theme(values.get("name").into())
    }
}
