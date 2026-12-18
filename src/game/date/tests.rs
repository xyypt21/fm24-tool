//! 游戏内日期计算的单元测试。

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

#[test]
fn age_uses_birthday_progress() {
    let date = |year, ordinal| Date::from_ordinal_date(year, ordinal).unwrap();
    // 1991-07-08 出生：2026-07-08 刚好 35 岁。
    assert_eq!(decimal_age(date(1991, 189), date(2026, 189)).unwrap(), 35.0);
    // 生日前约 19 天，显示 34.9。
    assert_eq!(decimal_age(date(1991, 189), date(2026, 170)).unwrap(), 34.9);
    // 生日前一天：34.997 截断为 34.9，不会四舍五入成 35.0。
    assert_eq!(decimal_age(date(1991, 189), date(2026, 188)).unwrap(), 34.9);
}

#[test]
fn dates_after_february_shift_with_leap_years() {
    let date = |year, ordinal| Date::from_ordinal_date(year, ordinal).unwrap();
    // 2000（闰年）3 月 1 日是第 61 天，2025（平年）3 月 1 日是第 60 天。
    // 按天数差算是 364 天，截断后为 24.9（还差一天满 25）。
    assert_eq!(decimal_age(date(2000, 61), date(2025, 60)).unwrap(), 24.9);
    // 2001（平年）3 月 1 日是第 60 天，2024（闰年）3 月 1 日是第 61 天。
    assert_eq!(decimal_age(date(2001, 60), date(2024, 61)).unwrap(), 23.0);
}

#[test]
fn leap_day_and_year_end_are_handled() {
    let date = |year, ordinal| Date::from_ordinal_date(year, ordinal).unwrap();
    // 2 月 29 日出生，非闰年 3 月 1 日满 25 岁。
    assert_eq!(decimal_age(date(2000, 60), date(2025, 60)).unwrap(), 25.0);
    // 闰年 12 月 31 日（年内第 366 天）对非闰年 12 月 31 日（第 365 天），
    // 按天数差算是 364 天，截断后为 24.9。
    assert_eq!(decimal_age(date(2000, 366), date(2025, 365)).unwrap(), 24.9);
}

#[test]
fn future_birthday_returns_error() {
    let date = |year, ordinal| Date::from_ordinal_date(year, ordinal).unwrap();
    // 生日晚于游戏日期。
    assert!(decimal_age(date(2030, 1), date(2026, 1)).is_err());
    assert!(decimal_age(date(2026, 2), date(2026, 1)).is_err());
}
