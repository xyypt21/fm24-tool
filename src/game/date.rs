//! 游戏内日期换算与一位小数年龄计算。

use anyhow::{Result, anyhow, bail};
use time::Date;

use crate::game_date::GameDate;

/// 将游戏内日期（年内第几天）转换为日历日期；日期无效时报错。
pub(crate) fn calendar_date(date: GameDate) -> Result<Date> {
    Date::from_ordinal_date(i32::from(date.year), date.day)
        .map_err(|error| anyhow!("日期无效（{} 年第 {} 天）：{error}", date.year, date.day))
}

/// 计算保留一位小数的年龄：比较今天与出生月日得到整岁，再把出生至今的天数
/// 除以 365.25，扣掉整岁后作为小数部分。
///
/// 2 月 29 日出生者在非闰年 3 月 1 日前仍算未过生日。生日当天小数部分不会
/// 因闰年分布落到负数，结果向下截断到一位小数，避免生日前提前进位。
pub(crate) fn decimal_age(dob: Date, today: Date) -> Result<f64> {
    if dob > today {
        bail!("生日晚于游戏日期");
    }
    let mut years = today.year() - dob.year();
    if (today.month(), today.day()) < (dob.month(), dob.day()) {
        years -= 1;
    }
    let days = today.to_julian_day() - dob.to_julian_day();
    let fraction = (days as f64 / 365.25 - years as f64).clamp(0.0, 0.999_999);
    Ok(((years as f64 + fraction) * 10.0).floor() / 10.0)
}

#[cfg(test)]
mod tests;
