//! 球员成长：检测游戏月份推进，并按月提升 CA。

use anyhow::{Result, anyhow, bail};
use time::Date;

use super::Player;
use super::memory::{read_u16, read_u64, write_bytes};
use super::offsets;
use crate::process::FmProcess;

/// 读档次数与游戏月份相对上次记录的变化。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Progress {
    /// 读档次数与月份均未变化。
    Unchanged,
    /// 读档次数恰好增加 1。
    Reloaded,
    /// 月份恰好推进 1 个月。
    MonthAdvanced,
}

/// 比较当前读档次数、游戏日期与上次记录；次数只能增加 1，月份只能同月或推进 1 个月。
pub(crate) fn check_progress(
    last_save: u64,
    save: u64,
    last_game_date: Date,
    game_date: Date,
) -> Result<Progress> {
    if save != last_save {
        if save.checked_sub(last_save) != Some(1) {
            bail!("读档次数变化异常：{last_save} -> {save}");
        }
        return Ok(Progress::Reloaded);
    }
    let months = (game_date.year() - last_game_date.year()) * 12
        + i32::from(game_date.month() as u8)
        - i32::from(last_game_date.month() as u8);
    match months {
        0 => Ok(Progress::Unchanged),
        1 => Ok(Progress::MonthAdvanced),
        _ => bail!(
            "游戏月份变化异常：{:04}-{:02} -> {:04}-{:02}",
            last_game_date.year(),
            last_game_date.month() as u8,
            game_date.year(),
            game_date.month() as u8
        ),
    }
}

/// 读取当前读档次数；读取失败或次数为 0 时报错。
pub(crate) fn read_save_mark(fm: &FmProcess) -> Result<u64> {
    let object = read_u64(fm, fm.gp_base + offsets::SAVEGAME_OBJECT_RVA)?;
    let loads = read_u64(fm, object + offsets::SAVEGAME_LOADS_OFFSET)?;
    if loads == 0 {
        bail!("读档次数为 0");
    }
    Ok(loads)
}

/// 下个月 CA 是否会按年龄上限提升。
pub(crate) fn can_grow_ca(player: &Player) -> bool {
    player
        .ca
        .checked_add(1)
        .is_some_and(|ca| ca <= player.ca_limit)
}

/// 返回下个月 CA 会提升的球员副本。
pub(crate) fn find_growable_players(players: &[Player]) -> Vec<Player> {
    players
        .iter()
        .filter(|player| can_grow_ca(player))
        .cloned()
        .collect()
}

/// 将指定球员的 CA 提升 1，写回游戏内存并回读校验，返回提升人数。
pub(crate) fn raise_players_ca(fm: &FmProcess, growable: &mut [Player]) -> Result<usize> {
    let mut raised = 0;
    for player in growable {
        let ca = player.ca + 1;
        let addr = player.addr + offsets::CA_OFFSET;
        write_bytes(fm, addr, &ca.to_le_bytes())
            .map_err(|error| anyhow!("球员 {} CA 写入失败：{error}", player.name))?;
        let actual = read_u16(fm, addr)
            .map_err(|error| anyhow!("球员 {} CA 回读失败：{error}", player.name))?;
        if actual != ca {
            bail!(
                "球员 {} CA 回读校验失败：期望 {ca}，实际 {actual}",
                player.name
            );
        }
        player.ca = ca;
        raised += 1;
    }
    Ok(raised)
}

#[cfg(test)]
mod tests;
