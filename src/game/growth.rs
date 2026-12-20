//! 游戏月份推进时提升俱乐部球员 CA。

use anyhow::{Result, anyhow, bail};
use log::info;
use time::Date;

use super::date::month_advanced;
use super::memory::{lookup_schema_offset, read_u16};
use crate::model::{Player, sort_players};
use crate::process::FmProcess;
use crate::settings::Settings;

/// 筛选当前能够按每月增量提升 CA 且提升后不超过阈值的球员，
/// 保留游戏内实际 CA，不修改 CA 也不写入游戏内存。
///
/// 提升后超过 CA 阈值的球员不包含在结果中。
pub(super) fn preview_players(players: &[Player], ca_gain: u8) -> Vec<Player> {
    let mut preview: Vec<Player> = players
        .iter()
        .filter(|player| player.preview(ca_gain).is_some())
        .cloned()
        .collect();
    sort_players(&mut preview);
    preview
}

/// 游戏月份推进 1 个月时，提升球员 CA 并写入游戏内存、回读校验。
///
/// 同月不处理，球员 CA 保持不变；月份不是恰好下一个月时返回错误，也不提升 CA。
pub(super) fn raise_ca_on_new_month(
    fm: &FmProcess,
    players: &mut [Player],
    date: Date,
    last_game_date: &mut Date,
    settings: &Settings,
) -> Result<()> {
    let previous = *last_game_date;
    let advanced = month_advanced(previous, date)?;
    *last_game_date = date;
    if !advanced {
        return Ok(());
    }

    let ca_offset = lookup_schema_offset(fm, "p_ca")? as u64;
    let mut raised = 0;
    for player in players.iter_mut() {
        let Some(ca) = player.write(settings) else {
            continue;
        };
        let address = player.addr + ca_offset;
        let describe_failure = |action: &str| {
            format!(
                "已提升 {raised} 名球员后，球员 {} 的 CA {action}",
                player.name
            )
        };
        fm.write_bytes(address, &ca.to_le_bytes())
            .map_err(|error| anyhow!("{}：{error}", describe_failure("写入失败")))?;
        let actual = read_u16(fm, address)
            .map_err(|error| anyhow!("{}：{error}", describe_failure("回读失败")))?;
        if actual != ca {
            bail!(
                "{}：期望 {ca}，实际 {actual}",
                describe_failure("回读校验失败")
            );
        }
        raised += 1;
    }
    info!(
        "月份推进：{:04}-{:02} -> {:04}-{:02}，提升 {raised} 名球员 CA +{}",
        previous.year(),
        previous.month() as u8,
        date.year(),
        date.month() as u8,
        settings.ca_gain
    );
    if raised > 0 {
        sort_players(players);
    }
    Ok(())
}
