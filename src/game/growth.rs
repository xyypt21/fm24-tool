//! 游戏月份推进时提升俱乐部球员 CA。

use anyhow::{Result, anyhow, bail};
use log::info;
use time::Date;

use super::date::month_advanced;
use super::memory::{lookup_schema_offset, read_u16};
use crate::model::{Player, sort_players};
use crate::process::FmProcess;

/// 计算下个月能够提升 CA 的球员及其预览值，不写入游戏内存。
///
/// 已达到 CA 阈值的球员不包含在结果中。
pub(super) fn preview_players(players: &[Player], ca_gain: u8) -> Vec<Player> {
    let mut preview: Vec<Player> = players
        .iter()
        .filter_map(|player| {
            let mut preview = player.clone();
            preview.raise_ca(ca_gain).map(|_| preview)
        })
        .collect();
    sort_players(&mut preview);
    preview
}

/// 游戏月份推进 1 个月时，将俱乐部球员 CA 提升 `ca_gain`，但不超过各自的 CA 阈值。
///
/// 同月不处理；月份不是恰好下一个月时返回错误，不提升 CA。
/// 写入后回读校验，确认游戏内存已接受新值。
pub(super) fn raise_ca_on_new_month(
    fm: &FmProcess,
    players: &mut [Player],
    date: Date,
    last_game_date: &mut Date,
    ca_gain: u8,
) -> Result<()> {
    let previous = *last_game_date;
    let advance = month_advanced(previous, date)?;
    *last_game_date = date;
    if !advance {
        return Ok(());
    }

    let ca_offset = lookup_schema_offset(fm, "p_ca")? as u64;
    let raised = raise_players_ca(fm, players, ca_offset, ca_gain)?;
    info!(
        "月份推进：{:04}-{:02} -> {:04}-{:02}，提升 {raised} 名球员 CA +{ca_gain}",
        previous.year(),
        previous.month() as u8,
        date.year(),
        date.month() as u8
    );
    sort_players(players);
    Ok(())
}

/// 提升未达 CA 阈值的球员 CA，返回提升人数。
fn raise_players_ca(
    fm: &FmProcess,
    players: &mut [Player],
    ca_offset: u64,
    ca_gain: u8,
) -> Result<usize> {
    let mut raised = 0;
    for player in players {
        match raise_player_ca(fm, player, ca_offset, ca_gain) {
            Ok(true) => raised += 1,
            Ok(false) => {}
            Err(error) => {
                return Err(error.context(format!("已提升 {raised} 名球员后 CA 提升失败")));
            }
        }
    }
    Ok(raised)
}

/// 提升单个球员 CA 并写回校验；已达到 CA 阈值时返回 `Ok(false)`。
fn raise_player_ca(
    fm: &FmProcess,
    player: &mut Player,
    ca_offset: u64,
    ca_gain: u8,
) -> Result<bool> {
    let Some(ca) = player.raise_ca(ca_gain) else {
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
