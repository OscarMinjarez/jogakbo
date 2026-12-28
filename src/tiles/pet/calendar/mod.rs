//! What the date changes where the cat lives.
mod holidays;
mod korean;

pub use holidays::{Holiday, Holidays};

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Date {
    pub year: i64,
    /// From 1.
    pub month: i64,
    pub day: i64,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Season {
    Spring,
    Summer,
    Autumn,
    Winter,
}

impl Date {
    /// From the days since the first one of 1970.
    pub fn from_days(days: i64) -> Date {
        // counting the years from March, the 29th of February is the last day
        const DAYS_IN_400_YEARS: i64 = 146_097;
        const DAYS_FROM_YEAR_0: i64 = 719_468;
        let days = days + DAYS_FROM_YEAR_0;
        let cycle = days.div_euclid(DAYS_IN_400_YEARS);
        let day = days.rem_euclid(DAYS_IN_400_YEARS);
        let year = (day - day / 1460 + day / 36_524 - day / 146_096) / 365;
        let day_of_year = day - (365 * year + year / 4 - year / 100);
        let month = (5 * day_of_year + 2) / 153;
        let (day, month) = (day_of_year - (153 * month + 2) / 5 + 1, (month + 2) % 12 + 1);
        Date { year: cycle * 400 + year + i64::from(month <= 2), month, day }
    }

    /// The month and the day together: 1225 is Christmas.
    pub fn in_year(self) -> i64 {
        self.month * 100 + self.day
    }
}

impl Season {
    pub fn at(date: Date, is_south: bool) -> Season {
        let north = match date.in_year() {
            320..=620 => Season::Spring,
            621..=921 => Season::Summer,
            922..=1220 => Season::Autumn,
            _ => Season::Winter,
        };
        match north {
            _ if !is_south => north,
            Season::Spring => Season::Autumn,
            Season::Summer => Season::Winter,
            Season::Autumn => Season::Spring,
            Season::Winter => Season::Summer,
        }
    }
}

#[test]
fn dates() {
    let date = |days| {
        let Date { year, month, day } = Date::from_days(days);
        (year, month, day)
    };
    assert_eq!(date(0), (1970, 1, 1));
    assert_eq!(date(-1), (1969, 12, 31));
    assert_eq!(date(11_016), (2000, 2, 29));
    assert_eq!(date(20_815), (2026, 12, 28));
    assert_eq!(date(20_819), (2027, 1, 1));
}

#[test]
fn seasons() {
    let date = Date { year: 2026, month: 12, day: 28 };
    assert_eq!(Season::at(date, false), Season::Winter);
    assert_eq!(Season::at(date, true), Season::Summer);
    assert_eq!(Season::at(Date { month: 9, day: 22, ..date }, false), Season::Autumn);
}
