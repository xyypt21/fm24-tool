//! 球员成长：检测游戏月份推进，后续在此处理 CA 提升。

use anyhow::{Result, bail};
use time::Date;

/// 检查月份变化：同月返回 `Ok(false)`，恰好下个月返回 `Ok(true)`
/// （含 12 月到次年 1 月），其他变化报错。
pub(crate) fn is_month_advanced(previous: Date, current: Date) -> Result<bool> {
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

#[cfg(test)]
mod tests;
