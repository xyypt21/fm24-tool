//! 游戏内日期换算与年龄计算的测试。

use time::{Date, Month};

use super::{calendar_date, decimal_age, read_positions, read_u16};
use crate::game::offsets::{PLAYER_ATTRIBUTES_BEGIN, PLAYER_ATTRIBUTES_END, POSITIONS};
use crate::game_date::GameDate;

#[test]
fn read_u16_decodes_little_endian_from_buffer() {
    let bytes = [0x34, 0x12, 0xFF];
    assert_eq!(read_u16(&bytes, 0), 0x1234);
    assert_eq!(read_u16(&bytes, 1), 0xFF12);
}

#[test]
fn positions_keep_familiar_and_sort_descending() {
    let len = (PLAYER_ATTRIBUTES_END - PLAYER_ATTRIBUTES_BEGIN) as usize;
    let mut attributes = vec![0u8; len];
    let index = |offset: u64| (offset - PLAYER_ATTRIBUTES_BEGIN) as usize;
    let offset = |label: &str| {
        POSITIONS
            .iter()
            .find(|(name, _)| *name == label)
            .expect("位置标签存在")
            .1
    };
    attributes[index(offset("GK"))] = 15;
    attributes[index(offset("DC"))] = 20;
    attributes[index(offset("MC"))] = 15;
    attributes[index(offset("ST"))] = 16;
    attributes[index(offset("DL"))] = 14;
    assert_eq!(read_positions(&attributes), ["DC", "ST", "GK", "MC"]);
}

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
fn age_uses_365_25_day_year() {
    let date = |year, month, day| {
        Date::from_calendar_date(year, Month::try_from(month).unwrap(), day).unwrap()
    };
    // 出生 2000-03-01，到 2025-03-01 共 9131 天，按 365.25 天计略低于 25。
    assert_eq!(
        decimal_age(date(2000, 3, 1), date(2025, 3, 1)).unwrap(),
        24.9
    );
    // 出生 2001-03-01，到 2024-03-01 共 8401 天，略高于 23。
    assert_eq!(
        decimal_age(date(2001, 3, 1), date(2024, 3, 1)).unwrap(),
        23.0
    );
}

#[test]
fn leap_day_and_year_end_are_handled() {
    let date = |year, ordinal| Date::from_ordinal_date(year, ordinal).unwrap();
    // 2 月 29 日出生：非闰年 2 月 28 日仍为 24.9，3 月 1 日满 25 岁，闰年当天满 24 岁。
    assert_eq!(decimal_age(date(2000, 60), date(2025, 59)).unwrap(), 24.9);
    assert_eq!(decimal_age(date(2000, 60), date(2025, 60)).unwrap(), 25.0);
    assert_eq!(decimal_age(date(2000, 60), date(2024, 60)).unwrap(), 24.0);
    // 闰年 12 月 31 日出生，非闰年 12 月 31 日约满 25 岁。
    assert_eq!(decimal_age(date(2000, 366), date(2025, 365)).unwrap(), 24.9);
}

#[test]
fn future_birthday_returns_error() {
    let date = |year, ordinal| Date::from_ordinal_date(year, ordinal).unwrap();
    // 生日晚于游戏日期。
    assert!(decimal_age(date(2030, 1), date(2026, 1)).is_err());
    assert!(decimal_age(date(2026, 2), date(2026, 1)).is_err());
}

#[test]
fn invalid_game_dates_are_rejected() {
    assert!(calendar_date(GameDate { day: 0, year: 2026 }).is_err());
    assert!(
        calendar_date(GameDate {
            day: 366,
            year: 2026
        })
        .is_err()
    );
    assert!(
        calendar_date(GameDate {
            day: 1,
            year: 65535
        })
        .is_err()
    );
}
