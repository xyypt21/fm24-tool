//! 游戏内日期换算与一位小数年龄计算。

use anyhow::{Result, anyhow, bail};
use time::Date;

use crate::game_date::GameDate;

/// 将游戏内日期（年内第几天）转换为日历日期；日期无效时报错。
pub(crate) fn calendar_date(date: GameDate) -> Result<Date> {
    Date::from_ordinal_date(i32::from(date.year), date.day)
        .map_err(|error| anyhow!("日期无效（{} 年第 {} 天）：{error}", date.year, date.day))
}

/// 计算保留一位小数的年龄：出生至今的天数除以 365.25，向下截断到一位小数。
pub(crate) fn decimal_age(dob: Date, today: Date) -> Result<f64> {
    if dob > today {
        bail!("生日晚于游戏日期");
    }
    let days = today.to_julian_day() - dob.to_julian_day();
    Ok(((days as f64 / 365.25) * 10.0).floor() / 10.0)
}

#[cfg(test)]
mod tests;
