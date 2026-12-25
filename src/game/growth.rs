//! 球员成长：检测游戏月份推进，并按月提升 CA。

use anyhow::{Result, anyhow, bail};
use time::Date;

use super::memory::{read_u16, read_u64, write_bytes};
use super::offsets;
use super::{Player, sort_players};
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

/// 按年龄计算 CA 上限：低于 18 岁为 PA 的 70%，18-20 岁为 80%，
/// 20-22 岁为 90%，22-24 岁为 PA，24 岁及以上为当前 CA（不再增长）；百分比向下截断。
pub(crate) fn calculate_ca_limit(age: f64, ca: u16, pa: u16) -> u16 {
    let percent = if age >= 24.0 {
        return ca;
    } else if age < 18.0 {
        70
    } else if age < 20.0 {
        80
    } else if age < 22.0 {
        90
    } else {
        return pa;
    };
    ((u32::from(pa) * percent) / 100) as u16
}

/// 返回 CA +1 后不超过年龄对应上限时的下一 CA；不能提升时返回 `None`。
pub(crate) fn next_ca(player: &Player) -> Option<u16> {
    let ca = player.ca.checked_add(1)?;
    (ca <= calculate_ca_limit(player.age, player.ca, player.pa)).then_some(ca)
}

/// 返回下个月 CA 会提升的球员在列表中的索引及提升后的 CA。
pub(crate) fn find_growable_players(players: &[Player]) -> Vec<(usize, u16)> {
    players
        .iter()
        .enumerate()
        .filter_map(|(index, player)| next_ca(player).map(|ca| (index, ca)))
        .collect()
}

/// 将指定球员的 CA 提升到给定值，写回游戏内存并回读校验，返回提升人数。
pub(crate) fn raise_players_ca(
    fm: &FmProcess,
    players: &mut [Player],
    growable: &[(usize, u16)],
) -> Result<usize> {
    let mut raised = 0;
    for &(index, ca) in growable {
        let player = &mut players[index];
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
