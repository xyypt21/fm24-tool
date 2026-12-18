//! 月份推进检测的单元测试。

use super::*;

#[test]
fn calendar_date_decodes_day_of_year() {
    let date = |day, year| {
        calendar_date(GameDate { day, year })
            .ok()
            .map(|d| (d.year(), d.month() as u8, d.day()))
    };
    assert_eq!(date(1, 2026), Some((2026, 1, 1)));
    assert_eq!(date(31, 2026), Some((2026, 1, 31)));
    assert_eq!(date(32, 2026), Some((2026, 2, 1)));
    assert_eq!(date(60, 2026), Some((2026, 3, 1)));
    assert_eq!(date(60, 2024), Some((2024, 2, 29)));
    assert_eq!(date(61, 2024), Some((2024, 3, 1)));
    assert_eq!(date(365, 2026), Some((2026, 12, 31)));
    assert!(
        calendar_date(GameDate {
            day: 366,
            year: 2026
        })
        .is_err()
    );
    assert!(calendar_date(GameDate { day: 0, year: 2026 }).is_err());
}

#[test]
fn month_change_allows_only_next_month() {
    let date = |year, month, day| {
        Date::from_calendar_date(year, time::Month::try_from(month).unwrap(), day).unwrap()
    };
    assert_eq!(
        month_advanced(date(2026, 1, 1), date(2026, 1, 31)).unwrap(),
        false
    );
    assert_eq!(
        month_advanced(date(2026, 1, 31), date(2026, 2, 1)).unwrap(),
        true
    );
    assert_eq!(
        month_advanced(date(2026, 12, 31), date(2027, 1, 1)).unwrap(),
        true
    );
    assert!(month_advanced(date(2026, 1, 1), date(2026, 3, 1)).is_err());
    assert!(month_advanced(date(2026, 12, 1), date(2026, 1, 1)).is_err());
    assert!(month_advanced(date(2026, 12, 1), date(2028, 1, 1)).is_err());
    assert!(month_advanced(date(2027, 1, 1), date(2026, 1, 1)).is_err());
    assert!(month_advanced(date(2026, 5, 1), date(2027, 6, 1)).is_err());
}
