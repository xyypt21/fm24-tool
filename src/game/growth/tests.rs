//! 月份推进判断的测试。

use time::{Date, Month};

use super::is_month_advanced;

#[test]
fn month_change_allows_only_next_month() {
    let date = |year, month, day| {
        Date::from_calendar_date(year, Month::try_from(month).unwrap(), day).unwrap()
    };
    assert!(!is_month_advanced(date(2026, 1, 1), date(2026, 1, 31)).unwrap());
    assert!(is_month_advanced(date(2026, 1, 31), date(2026, 2, 1)).unwrap());
    assert!(is_month_advanced(date(2026, 12, 31), date(2027, 1, 1)).unwrap());
    assert!(is_month_advanced(date(2026, 1, 1), date(2026, 3, 1)).is_err());
    assert!(is_month_advanced(date(2026, 12, 1), date(2026, 1, 1)).is_err());
    assert!(is_month_advanced(date(2026, 12, 1), date(2028, 1, 1)).is_err());
    assert!(is_month_advanced(date(2027, 1, 1), date(2026, 1, 1)).is_err());
    assert!(is_month_advanced(date(2026, 5, 1), date(2027, 6, 1)).is_err());
}
