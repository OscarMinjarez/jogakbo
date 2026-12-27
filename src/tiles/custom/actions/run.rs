//! Runs any command.
use super::{Effect, Start};
use crate::lang::tr;
use crate::tiles::custom::kit::{Action, Args, Shell};
use crate::tiles::custom::setting::Setting;
use std::path::{Path, PathBuf};

pub struct Run {
    dir: PathBuf,
}

impl Run {
    pub fn new(dir: &Path) -> Run {
        Run { dir: dir.into() }
    }
}

impl Action for Run {
    fn id(&self) -> &str {
        "run"
    }

    fn title(&self) -> String {
        tr("Command").into()
    }

    fn icon(&self) -> String {
        "icon terminal".into()
    }

    fn settings(&self) -> Vec<Setting> {
        vec![Setting::text("command", tr("Command"), "notify-send Hola").required()]
    }

    fn effect(&self, values: &Args) -> Effect {
        let line = values.get("command").into();
        Effect::Start(Start::Run(Shell { line, variables: vec![], dir: self.dir.clone() }))
    }
}
