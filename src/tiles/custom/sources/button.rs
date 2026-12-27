//! Nothing but its image, to be touched.
use crate::lang::tr;
use crate::tiles::custom::kit::{Args, Moment, Source};
use crate::tiles::custom::reading::Reading;

pub struct Button;

impl Source for Button {
    fn id(&self) -> &str {
        "button"
    }

    fn title(&self) -> String {
        tr("Button").into()
    }

    fn read(&self, _: &str, _: &Args, _: &Moment) -> Reading {
        Reading::default()
    }

    fn has_image(&self) -> bool {
        true
    }

    fn image(&self) -> Option<String> {
        Some("icon rocket".into())
    }

    fn needs_options(&self) -> bool {
        true
    }
}
