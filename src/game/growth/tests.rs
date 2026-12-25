//! 进度变化判断的测试。

use time::{Date, Month};

use super::{Progress, check_progress};

fn date(year: i32, month: u8, day: u8) -> Date {
    Date::from_calendar_date(year, Month::try_from(month).unwrap(), day).unwrap()
}

#[test]
fn unchanged_when_save_and_month_are_same() {
    let previous = date(2026, 1, 31);
    let current = date(2026, 1, 1);
    assert_eq!(
        check_progress(3, 3, previous, current).unwrap(),
        Progress::Unchanged
    );
}

#[test]
fn reloaded_when_save_count_increases_by_one() {
    let previous = date(2026, 1, 31);
    let current = date(2026, 4, 1);
    assert_eq!(
        check_progress(3, 4, previous, current).unwrap(),
        Progress::Reloaded
    );
    assert_eq!(
        check_progress(0, 1, previous, current).unwrap(),
        Progress::Reloaded
    );
}

#[test]
fn rejects_other_save_count_changes() {
    let previous = date(2026, 1, 31);
    let current = date(2026, 2, 1);
    assert!(check_progress(3, 3, previous, current).is_ok());
    assert!(check_progress(3, 5, previous, current).is_err());
    assert!(check_progress(3, 2, previous, current).is_err());
}

#[test]
fn month_advanced_only_by_one() {
    let date = |year, month, day| {
        Date::from_calendar_date(year, Month::try_from(month).unwrap(), day).unwrap()
    };
    assert_eq!(
        check_progress(3, 3, date(2026, 1, 31), date(2026, 2, 1)).unwrap(),
        Progress::MonthAdvanced
    );
    assert_eq!(
        check_progress(3, 3, date(2026, 12, 31), date(2027, 1, 1)).unwrap(),
        Progress::MonthAdvanced
    );
    assert!(check_progress(3, 3, date(2026, 1, 1), date(2026, 3, 1)).is_err());
    assert!(check_progress(3, 3, date(2026, 12, 1), date(2026, 1, 1)).is_err());
    assert!(check_progress(3, 3, date(2026, 12, 1), date(2028, 1, 1)).is_err());
    assert!(check_progress(3, 3, date(2027, 1, 1), date(2026, 1, 1)).is_err());
    assert!(check_progress(3, 3, date(2026, 5, 1), date(2027, 6, 1)).is_err());
}
