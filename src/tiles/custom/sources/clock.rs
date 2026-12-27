//! The hour of the PC.
use crate::lang::tr;
use crate::tiles::custom::kit::{Args, Moment, Source};
use crate::tiles::custom::reading::Reading;

pub struct Clock;

impl Source for Clock {
    fn id(&self) -> &str {
        "clock"
    }

    fn title(&self) -> String {
        tr("Clock").into()
    }

    fn read(&self, _: &str, _: &Args, moment: &Moment) -> Reading {
        let (weekday, minutes) = moment.pc.clock(moment.now);
        let days = [
            tr("Sunday"),
            tr("Monday"),
            tr("Tuesday"),
            tr("Wednesday"),
            tr("Thursday"),
            tr("Friday"),
            tr("Saturday"),
        ];
        Reading::new(format!("{}:{:02}", minutes / 60, minutes % 60), days[weekday as usize % 7])
    }
}
