//! 游戏内日期换算与一位小数年龄计算。

use anyhow::{Result, anyhow, bail};
use time::{Date, Month};

use crate::game_date::GameDate;

/// 将游戏内日期（年内第几天）转换为日历日期；日期无效时报错。
pub(crate) fn calendar_date(date: GameDate) -> Result<Date> {
    Date::from_ordinal_date(i32::from(date.year), date.day)
        .map_err(|error| anyhow!("日期无效（{} 年第 {} 天）：{error}", date.year, date.day))
}

/// 返回指定年份的生日；2 月 29 日出生者在非闰年按 3 月 1 日过生日。
fn birthday_in_year(dob: Date, year: i32) -> Result<Date> {
    dob.replace_year(year)
        .or_else(|_| Date::from_calendar_date(year, Month::March, 1))
        .map_err(|error| anyhow!("出生日期超出可计算范围：{error}"))
}

/// 计算保留一位小数的年龄：整岁数加上相对今年生日已过天数除以 365.25。
///
/// 2 月 29 日出生者在非闰年按 3 月 1 日过生日；生日前用负天数自然落在上一岁，
/// 结果向下截断到一位小数，生日前不会提前进位成整岁。
pub(crate) fn decimal_age(dob: Date, today: Date) -> Result<f64> {
    if dob > today {
        bail!("生日晚于游戏日期");
    }
    let birthday = birthday_in_year(dob, today.year())?;
    let years = today.year() - dob.year();
    let elapsed = today.to_julian_day() - birthday.to_julian_day();
    let age = years as f64 + elapsed as f64 / 365.25;
    // 向下截断到一位小数，避免生日前被四舍五入成整岁。
    Ok((age * 10.0).floor() / 10.0)
}

#[cfg(test)]
mod tests;
