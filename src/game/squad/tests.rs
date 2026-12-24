//! 一位小数年龄计算的测试。

use crate::game_date::GameDate;

use super::{age_in_years, day_of_year, month_day};

fn date(day: u16, year: u16) -> GameDate {
    GameDate { day, year }
}

#[test]
fn birthday_resets_fraction_to_zero() {
    // Van Dijk：1991-07-08，生日当天满 35 岁。
    assert_eq!(age_in_years((189, 1991), date(189, 2026)), Some(35.0));
    // 同一天生日的新生儿。
    assert_eq!(age_in_years((195, 2026), date(195, 2026)), Some(0.0));
}

#[test]
fn fraction_increments_by_tenths_after_birthday() {
    let dob = (189, 1991);
    // 生日后第 36 天仍为 35.0，第 37 天进到 35.1。
    assert_eq!(age_in_years(dob, date(189 + 36, 2026)), Some(35.0));
    assert_eq!(age_in_years(dob, date(189 + 37, 2026)), Some(35.1));
    assert_eq!(age_in_years(dob, date(189 + 73, 2026)), Some(35.2));
}

#[test]
fn fraction_before_birthday_stays_below_next_year() {
    // 1991-07-20 出生，2026-07-14 尚未过生日：满 34 岁，进度 359/365 ≈ 0.98。
    let dob = (201, 1991);
    assert_eq!(age_in_years(dob, date(195, 2026)), Some(34.9));
    assert_eq!(age_in_years(dob, date(200, 2026)), Some(34.9));
    assert_eq!(age_in_years(dob, date(201, 2026)), Some(35.0));
}

#[test]
fn leap_day_birthday_uses_calendar_birthday() {
    // 2000-02-29 出生：非闰年 2 月 28 日仍是 24.9，3 月 1 日满 25。
    let dob = (60, 2000);
    assert_eq!(age_in_years(dob, date(59, 2025)), Some(24.9));
    assert_eq!(age_in_years(dob, date(60, 2025)), Some(25.0));
    assert_eq!(age_in_years(dob, date(60, 2024)), Some(24.0));
}

#[test]
fn invalid_birthdays_are_rejected() {
    assert_eq!(age_in_years((0, 1991), date(195, 2026)), None);
    assert_eq!(age_in_years((189, 1991), date(0, 2026)), None);
    assert_eq!(age_in_years((189, 1991), date(195, 2026)), Some(35.0));
    assert_eq!(age_in_years((10, 2027), date(195, 2026)), None);
}

#[test]
fn month_day_and_day_of_year_round_trip() {
    assert_eq!(month_day(189, 2026), Some((7, 8)));
    assert_eq!(day_of_year(7, 8, 2026), 189);
    assert_eq!(month_day(60, 2000), Some((2, 29)));
    assert_eq!(day_of_year(2, 29, 2000), 60);
    // 非闰年的 2 月 29 日按 3 月 1 日计。
    assert_eq!(day_of_year(2, 29, 2025), 60);
    assert_eq!(month_day(366, 2026), None);
}
