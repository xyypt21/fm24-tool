//! 提升俱乐部球员 CA 并写入游戏内存。

use anyhow::{Result, anyhow, bail};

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

/// 提升球员 CA 并写入游戏内存、回读校验，返回实际提升人数。
///
/// 已不能提升的球员保持不变；至少有球员提升时重新排序。
pub(super) fn raise_players_ca(
    fm: &FmProcess,
    players: &mut [Player],
    settings: &Settings,
) -> Result<usize> {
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
    if raised > 0 {
        sort_players(players);
    }
    Ok(raised)
}
