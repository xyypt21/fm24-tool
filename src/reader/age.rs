//! 球员年龄计算。

use anyhow::{Result, bail};

use crate::game_date::GameDate;

/// 计算保留一位小数的年龄：年数差加上年内天数差占一年的比例。
///
/// 直接用「年内第几天」相减，一年统一按 366 天算，不判断闰年和该年
/// 天数。生日未到时天数差为负，结果自然落在上一岁。闰年最多带来约
/// 2 天误差，对保留一位小数（约 36 天）的显示没有影响。结果向下
/// 截断，生日前不会提前进位成整岁。
pub(super) fn decimal_age(dob_day: u16, dob_year: u16, today: GameDate) -> Result<f64> {
    let years = i64::from(today.year) - i64::from(dob_year);
    let days = i64::from(today.day) - i64::from(dob_day);
    if years < 0 {
        bail!("生日晚于游戏日期");
    }

    let age = years as f64 + days as f64 / 366.0;
    // 向下截断到一位小数，避免生日前被四舍五入成整岁。
    Ok((age * 10.0).floor() / 10.0)
}

#[cfg(test)]
mod tests;
