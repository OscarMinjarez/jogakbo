//! The free space of a disk.
use crate::lang::{fill, tr};
use crate::platform::disk_space;
use crate::tiles::custom::kit::{Args, Moment, Source};
use crate::tiles::custom::reading::Reading;
use crate::tiles::custom::setting::{Kind, Setting};
use std::cell::RefCell;
use std::collections::HashMap;

/// It is not asked at each step.
const SECONDS: f64 = 10.0;
const GIGABYTE: f64 = 1e9;
const USUAL_FOLDER: &str = if cfg!(windows) { "C:\\" } else { "/" };

/// When it was read, and its free and total bytes. None if the folder does not exist.
type Disk = (f64, Option<(u64, u64)>);

/// By folder.
#[derive(Default)]
pub struct Disks(RefCell<HashMap<String, Disk>>);

impl Disks {
    fn space(&self, folder: &str, now: f64) -> Option<(u64, u64)> {
        let mut disks = self.0.borrow_mut();
        if let Some((_, space)) = disks.get(folder).filter(|disk| (0.0..SECONDS).contains(&(now - disk.0))) {
            return *space;
        }
        let space = disk_space(folder).filter(|(_, total)| *total > 0);
        disks.insert(folder.into(), (now, space));
        space
    }
}

impl Source for Disks {
    fn id(&self) -> &str {
        "disk"
    }

    fn title(&self) -> String {
        tr("Disk").into()
    }

    fn settings(&self) -> Vec<Setting> {
        let kind = Kind::Text { example: USUAL_FOLDER.into(), is_required: false };
        vec![Setting::new("folder", tr("Folder"), USUAL_FOLDER, kind)]
    }

    fn read(&self, _: &str, values: &Args, moment: &Moment) -> Reading {
        let folder = Some(values.get("folder")).filter(|folder| !folder.is_empty()).unwrap_or(USUAL_FOLDER);
        let Some((free, total)) = self.space(folder, moment.now) else { return Reading::missing() };
        let (free, total) = (free as f64, total as f64);
        let gigabytes = |bytes: f64| format!("{:.0}", bytes / GIGABYTE);
        Reading {
            percent: Some((total - free) / total * 100.0),
            ..Reading::new(format!("{} GB", gigabytes(free)), fill("free of {} GB", &[&gigabytes(total)]))
        }
    }

    fn has_bar(&self) -> bool {
        true
    }
}
