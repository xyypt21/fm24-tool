//! 球员成长：检测游戏月份推进，并按月提升 CA。

use anyhow::{Result, anyhow, bail};
use time::Date;

use super::memory::{read_u16, read_u64, write_bytes};
use super::offsets;
use super::{Player, sort_players};
use crate::process::FmProcess;

/// 检查读档次数是否相对上次基准发生变化并更新基准；首次调用只建立基准，返回 `false`。
pub(crate) fn is_reloaded(fm: &FmProcess, last_save: &mut Option<u64>) -> Result<bool> {
    let object = read_u64(fm, fm.gp_base + offsets::SAVEGAME_OBJECT_RVA)?;
    if !(0x10000..0x7FFF_FFFF_FFFF).contains(&object) {
        bail!("存档对象地址无效：0x{object:X}");
    }
    let loads = read_u64(fm, object + offsets::SAVEGAME_LOADS_OFFSET)?;
    if loads == 0 {
        bail!("读档次数为 0");
    }
    let reloaded = last_save.is_some_and(|previous| previous != loads);
    *last_save = Some(loads);
    Ok(reloaded)
}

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

/// 将 CA 提升 1 后不超过 PA 的球员提升 1，写回游戏内存并回读校验，返回提升人数。
pub(crate) fn raise_players_ca(fm: &FmProcess, players: &mut [Player]) -> Result<usize> {
    let mut raised = 0;
    for player in players.iter_mut() {
        let Some(ca) = player.ca.checked_add(1).filter(|&ca| ca <= player.pa) else {
            continue;
        };
        let addr = player.addr + offsets::CA_OFFSET;
        let describe_failure = |action: &str| {
            format!(
                "已提升 {raised} 名球员后，球员 {} 的 CA {action}",
                player.name
            )
        };
        write_bytes(fm, addr, &ca.to_le_bytes())
            .map_err(|error| anyhow!("{}：{error}", describe_failure("写入失败")))?;
        let actual = read_u16(fm, addr)
            .map_err(|error| anyhow!("{}：{error}", describe_failure("回读失败")))?;
        if actual != ca {
            bail!(
                "{}：期望 {ca}，实际 {actual}",
                describe_failure("回读校验失败")
            );
        }
        player.ca = ca;
        raised += 1;
    }
    if raised > 0 {
        sort_players(players);
    }
    Ok(raised)
}

#[cfg(test)]
mod tests;
