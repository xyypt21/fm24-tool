//! 游戏月份推进检测及球员 CA 提升。

use anyhow::{Result, anyhow, bail};
use log::info;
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
/// 不提升 CA。写入后回读校验，确认游戏内存已接受新值。
pub(super) fn raise_ca_on_new_month(
    fm: &FmProcess,
    players: &mut [Player],
    date: Date,
    last_game_date: &mut Option<Date>,
) -> Result<()> {
    let previous = *last_game_date;
    let advance = match previous {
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
    let mut raised = 0;
    let mut full = 0;
    for player in players.iter_mut() {
        let Some(ca) = player.raise_ca() else {
            full += 1;
            continue;
        };
        let addr = player.addr + ca_offset;
        fm.write_bytes(addr, &ca.to_le_bytes())
            .map_err(|e| anyhow!("球员 {} 的 CA 写入失败：{e}", player.name))?;
        let written = fm
            .read_bytes(addr, 2)
            .map_err(|e| anyhow!("球员 {} 的 CA 回读失败：{e}", player.name))?;
        let written = u16::from_le_bytes([written[0], written[1]]);
        if written != ca {
            bail!(
                "球员 {} 的 CA 回读校验失败：期望 {ca}，实际 {written}",
                player.name
            );
        }
        raised += 1;
    }
    if let Some(previous) = previous {
        info!(
            "月份推进：{:04}-{:02} -> {:04}-{:02}，提升 {raised} 名球员 CA，{full} 人已达 PA",
            previous.year(),
            previous.month() as u8,
            date.year(),
            date.month() as u8
        );
    }
    players.sort_by(|a, b| b.ca().cmp(&a.ca()).then_with(|| a.name.cmp(&b.name)));
    Ok(())
}

#[cfg(test)]
mod tests;
