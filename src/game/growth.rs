//! 游戏月份推进时提升俱乐部球员 CA。

use anyhow::{Result, anyhow, bail};
use log::info;
use time::Date;

use super::month::month_advanced;
use crate::model::{Player, sort_players};
use crate::process::FmProcess;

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
    sort_players(players);
    Ok(())
}
