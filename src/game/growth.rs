//! 游戏月份推进时提升俱乐部球员 CA。

use anyhow::{Result, anyhow, bail};
use log::info;
use time::Date;

use super::date::month_advanced;
use super::memory::read_u16;
use crate::model::{Player, sort_players};
use crate::offsets::schema_offset;
use crate::process::FmProcess;

/// 游戏月份推进 1 个月时，将俱乐部全部球员的 CA 提升 1（不超过 PA）。
///
/// 同月不处理；月份不是恰好下一个月时返回错误，不提升 CA。
/// 写入后回读校验，确认游戏内存已接受新值。
pub(super) fn raise_ca_on_new_month(
    fm: &FmProcess,
    players: &mut [Player],
    date: Date,
    last_game_date: &mut Date,
) -> Result<()> {
    let previous = *last_game_date;
    let advance = month_advanced(previous, date)?;
    *last_game_date = date;
    if !advance {
        return Ok(());
    }

    let ca_offset = schema_offset(fm, "p_ca")? as u64;
    let (raised, full) = raise_players_ca(fm, players, ca_offset)?;
    info!(
        "月份推进：{:04}-{:02} -> {:04}-{:02}，提升 {raised} 名球员 CA，{full} 人已达 PA",
        previous.year(),
        previous.month() as u8,
        date.year(),
        date.month() as u8
    );
    sort_players(players);
    Ok(())
}

/// 提升全部球员的 CA，返回（提升人数，已达 PA 人数）。
fn raise_players_ca(
    fm: &FmProcess,
    players: &mut [Player],
    ca_offset: u64,
) -> Result<(usize, usize)> {
    let mut raised = 0;
    let mut full = 0;
    for player in players {
        if raise_player_ca(fm, player, ca_offset)? {
            raised += 1;
        } else {
            full += 1;
        }
    }
    Ok((raised, full))
}

/// 提升单个球员的 CA 并写回校验；已达 PA 时返回 `Ok(false)`。
fn raise_player_ca(fm: &FmProcess, player: &mut Player, ca_offset: u64) -> Result<bool> {
    let Some(ca) = player.raise_ca() else {
        return Ok(false);
    };
    let addr = player.addr + ca_offset;
    fm.write_bytes(addr, &ca.to_le_bytes())
        .map_err(|e| anyhow!("球员 {} 的 CA 写入失败：{e}", player.name))?;
    let written =
        read_u16(fm, addr).map_err(|e| anyhow!("球员 {} 的 CA 回读失败：{e}", player.name))?;
    if written != ca {
        bail!(
            "球员 {} 的 CA 回读校验失败：期望 {ca}，实际 {written}",
            player.name
        );
    }
    Ok(true)
}
