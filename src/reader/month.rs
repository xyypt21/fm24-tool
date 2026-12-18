//! 游戏日期换算与月份推进判断。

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

#[cfg(test)]
mod tests;
