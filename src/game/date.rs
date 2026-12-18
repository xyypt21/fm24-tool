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
    let previous_month = (previous.year(), previous.month() as u8);
    let current_month = (current.year(), current.month() as u8);
    if previous_month == current_month {
        return Ok(false);
    }
    let (prev_year, prev_month) = previous_month;
    let next = if prev_month == 12 {
        (prev_year + 1, 1)
    } else {
        (prev_year, prev_month + 1)
    };
    if current_month == next {
        return Ok(true);
    }
    let (cur_year, cur_month) = current_month;
    bail!(
        "游戏月份变化异常：{:04}-{:02} -> {:04}-{:02}",
        prev_year,
        prev_month,
        cur_year,
        cur_month
    )
}

/// 计算保留一位小数的年龄：年数差加上年内天数差占一年的比例。
///
/// 直接用「年内第几天」相减，一年统一按 366 天算，不判断闰年和该年
/// 天数。生日未到时天数差为负，结果自然落在上一岁。闰年最多带来约
/// 2 天误差，对保留一位小数（约 36 天）的显示没有影响。结果向下
/// 截断，生日前不会提前进位成整岁。
pub(super) fn decimal_age(dob_day: u16, dob_year: u16, today: Date) -> Result<f64> {
    let years = i64::from(today.year()) - i64::from(dob_year);
    let days = i64::from(today.ordinal()) - i64::from(dob_day);
    if years < 0 {
        bail!("生日晚于游戏日期");
    }

    let age = years as f64 + days as f64 / 366.0;
    // 向下截断到一位小数，避免生日前被四舍五入成整岁。
    Ok((age * 10.0).floor() / 10.0)
}

#[cfg(test)]
mod tests;
