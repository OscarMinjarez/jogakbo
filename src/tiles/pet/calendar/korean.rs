//! The Korean holidays that follow the moon.
use super::Date;

/// Seollal, the new year, and Chuseok, the harvest: month and day of each one, from this year.
const FIRST_YEAR: i64 = 2026;
const DAYS: [(i64, i64); 20] = [
    (217, 925),
    (207, 915),
    (127, 1003),
    (213, 922),
    (203, 912),
    (123, 1001),
    (211, 919),
    (131, 908),
    (219, 927),
    (208, 916),
    (128, 1004),
    (215, 924),
    (204, 913),
    (124, 1002),
    (212, 921),
    (201, 910),
    (122, 928),
    (210, 917),
    (130, 1005),
    (217, 925),
];

fn days(year: i64) -> Option<(i64, i64)> {
    DAYS.get(usize::try_from(year - FIRST_YEAR).ok()?).copied()
}

/// These holidays last three days, with the main one in the middle.
fn is_near(date: Date, day: i64) -> bool {
    let (month, last) = (day / 100, if day / 100 == 9 { 30 } else { 31 });
    let before = if day % 100 == 1 { (month - 1) * 100 + if month == 10 { 30 } else { 31 } } else { day - 1 };
    let after = if day % 100 == last { (month + 1) * 100 + 1 } else { day + 1 };
    [before, day, after].contains(&date.in_year())
}

pub fn is_seollal(date: Date) -> bool {
    days(date.year).is_some_and(|(seollal, _)| is_near(date, seollal))
}

pub fn is_chuseok(date: Date) -> bool {
    days(date.year).is_some_and(|(_, chuseok)| is_near(date, chuseok))
}

#[test]
fn three_days() {
    let date = |year, month, day| Date { year, month, day };
    assert!([16, 17, 18].iter().all(|&day| is_seollal(date(2026, 2, day))));
    assert!(!is_seollal(date(2026, 2, 19)) && !is_seollal(date(2025, 1, 29)));
    assert!(is_chuseok(date(2031, 9, 30)) && is_chuseok(date(2031, 10, 2)));
    assert!(is_seollal(date(2033, 2, 1)) && is_seollal(date(2041, 1, 31)));
}
