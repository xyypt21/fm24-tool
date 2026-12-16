//! 游戏月份推进检测及球员 CA 提升。

use anyhow::{Result, anyhow, bail};
use time::Date;

use crate::game_date::GameDate;
use crate::model::Player;
use crate::process::FmProcess;

/// 将游戏内日期（年内第几天）转换为日历日期；日期无效时报错。
pub(super) fn calendar_date(date: GameDate) -> Result<Date> {
    Date::from_ordinal_date(i32::from(date.year), date.day)
        .map_err(|e| anyhow!("游戏日期无效（{} 年第 {} 天）：{e}", date.year, date.day))
}

/// 检查月份变化：同月返回 `Ok(false)`，恰好下个月返回 `Ok(true)`
/// （含 12 月到次年 1 月），其他变化报错。
fn month_advanced(previous: Date, current: Date) -> Result<bool> {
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

/// 游戏月份推进 1 个月时，将俱乐部全部球员的 CA 提升 1（不超过 PA）。
///
/// 首次观察只记录当前月份。同月不处理；月份不是恰好下一个月时返回错误，
/// 不提升 CA。
pub(super) fn raise_ca_on_new_month(
    fm: &FmProcess,
    players: &mut [Player],
    last_game_date: &mut Option<Date>,
) -> Result<()> {
    let Some(today) = fm.game_date() else {
        return Ok(());
    };
    let date = calendar_date(today)?;
    let advance = match *last_game_date {
        Some(previous) => month_advanced(previous, date)?,
        None => false,
    };
    *last_game_date = Some(date);
    if !advance {
        return Ok(());
    }
    let ca_offset = fm
        .schemas()
        .offset_of("p_ca")
        .ok_or_else(|| anyhow!("p_ca 未映射"))? as u64;
    for player in players.iter_mut() {
        let Some(ca) = player.raise_ca() else {
            continue;
        };
        fm.write_bytes(player.addr + ca_offset, &ca.to_le_bytes())
            .map_err(|e| anyhow!("球员 {} 的 CA 写入失败：{e}", player.name))?;
    }
    players.sort_by(|a, b| b.ca().cmp(&a.ca()).then_with(|| a.name.cmp(&b.name)));
    Ok(())
}

#[cfg(test)]
mod tests;
