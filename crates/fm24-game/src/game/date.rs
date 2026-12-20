//! 游戏内日期计算：日历换算、月份推进判断与球员年龄。

use anyhow::{Result, anyhow, bail};
use time::Date;

use crate::game_date::GameDate;

/// 将游戏内日期（年内第几天）转换为日历日期；日期无效时报错。
pub(super) fn calendar_date(date: GameDate) -> Result<Date> {
    Date::from_ordinal_date(i32::from(date.year), date.day)
        .map_err(|e| anyhow!("游戏日期无效（{} 年第 {} 天）：{e}", date.year, date.day))
}

/// 检查月份变化：同月返回 `Ok(false)`，恰好下个月返回 `Ok(true)`
/// （含 12 月到次年 1 月），其他变化报错。
pub(super) fn month_advanced(previous: Date, current: Date) -> Result<bool> {
    let months = (current.year() - previous.year()) * 12 + i32::from(current.month() as u8)
        - i32::from(previous.month() as u8);
    match months {
        0 => Ok(false),
        1 => Ok(true),
        _ => bail!(
            "游戏月份变化异常：{:04}-{:02} -> {:04}-{:02}",
            previous.year(),
            previous.month() as u8,
            current.year(),
            current.month() as u8
        ),
    }
}

/// 返回指定年份对应的生日；2 月 29 日出生者在非闰年按 3 月 1 日过生日。
fn resolve_birthday_in_year(dob: Date, year: i32) -> Date {
    Date::from_calendar_date(year, dob.month(), dob.day()).unwrap_or_else(|_| {
        Date::from_calendar_date(year, time::Month::March, 1).expect("3 月 1 日一定是有效日期")
    })
}

/// 计算保留一位小数的年龄：满岁数加上一岁区间内已过天数占该区间总天数的比例。
///
/// 一岁区间按实际日历天数计算（闰年为 366 天），2 月 29 日出生者在非闰年
/// 按 3 月 1 日过生日。结果向下截断到一位小数，生日前不会提前进位成整岁。
pub(super) fn decimal_age(dob: Date, today: Date) -> Result<f64> {
    if dob > today {
        bail!("生日晚于游戏日期");
    }
    let mut years = today.year() - dob.year();
    let mut birthday = resolve_birthday_in_year(dob, today.year());
    if today < birthday {
        years -= 1;
        birthday = resolve_birthday_in_year(dob, today.year() - 1);
    }
    let next_birthday = resolve_birthday_in_year(dob, birthday.year() + 1);
    let elapsed = today.to_julian_day() - birthday.to_julian_day();
    let interval = next_birthday.to_julian_day() - birthday.to_julian_day();

    let age = years as f64 + elapsed as f64 / interval as f64;
    // 向下截断到一位小数，避免生日前被四舍五入成整岁。
    Ok((age * 10.0).floor() / 10.0)
}

#[cfg(test)]
mod tests;
