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

/// 游戏月份推进 1 个月时，将预览中的球员 CA 写入游戏内存并回读校验。
///
/// 同月不处理；月份不是恰好下一个月时返回错误，不写入 CA。
pub(super) fn raise_ca_on_new_month(
    fm: &FmProcess,
    preview: &[Player],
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
    let raised = write_players_ca(fm, preview, ca_offset)?;
    info!(
        "月份推进：{:04}-{:02} -> {:04}-{:02}，提升 {raised} 名球员 CA +{ca_gain}",
        previous.year(),
        previous.month() as u8,
        date.year(),
        date.month() as u8
    );
    Ok(())
}

/// 将预览后的 CA 写入游戏内存并回读校验，返回写入人数。
fn write_players_ca(fm: &FmProcess, players: &[Player], ca_offset: u64) -> Result<usize> {
    let mut written = 0;
    for player in players {
        let addr = player.addr + ca_offset;
        let ca = player.ca;
        fm.write_bytes(addr, &ca.to_le_bytes()).map_err(|e| {
            anyhow!("已提升 {written} 名球员后，球员 {} 的 CA 写入失败：{e}", player.name)
        })?;
        let actual = read_u16(fm, addr).map_err(|e| {
            anyhow!("已提升 {written} 名球员后，球员 {} 的 CA 回读失败：{e}", player.name)
        })?;
        if actual != ca {
            bail!(
                "已提升 {written} 名球员后，球员 {} 的 CA 回读校验失败：期望 {ca}，实际 {actual}",
                player.name
            );
        }
        written += 1;
    }
    Ok(written)
}
