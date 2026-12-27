//! Whatever a command writes.
use crate::lang::tr;
use crate::tiles::custom::kit::{Args, Moment, Shell, Source};
use crate::tiles::custom::reading::Reading;
use crate::tiles::custom::setting::Setting;
use std::path::{Path, PathBuf};

pub struct Script {
    dir: PathBuf,
}

impl Script {
    pub fn new(dir: &Path) -> Script {
        Script { dir: dir.into() }
    }
}

impl Source for Script {
    fn id(&self) -> &str {
        "script"
    }

    fn title(&self) -> String {
        tr("Your command").into()
    }

    fn settings(&self) -> Vec<Setting> {
        vec![Setting::text("command", tr("Command"), "echo 42").required()]
    }

    fn read(&self, _: &str, values: &Args, moment: &Moment) -> Reading {
        if values.get("command").is_empty() {
            return Reading::new(">_", tr("Whatever you want"));
        }
        moment.result.cloned().unwrap_or_else(Reading::missing)
    }

    fn command(&self, values: &Args) -> Option<Shell> {
        let line = Some(values.get("command")).filter(|line| !line.is_empty())?;
        Some(Shell { line: line.into(), variables: vec![], dir: self.dir.clone() })
    }

    fn has_bar(&self) -> bool {
        true
    }

    fn has_image(&self) -> bool {
        true
    }

    fn needs_options(&self) -> bool {
        true
    }

    fn needs_pc(&self) -> bool {
        true
    }
}
