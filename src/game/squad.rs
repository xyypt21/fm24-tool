//! 从所控俱乐部的全部球队读取球员信息。

use std::collections::HashSet;

use anyhow::{Result, anyhow, bail};
use time::Date;

use super::memory::{read_bytes, read_pointer_vector, read_u8, read_u16, read_u64};
use super::offsets;
use super::{Player, sort_players};
use crate::game_date::GameDate;
use crate::player::read_player_name;
use crate::process::FmProcess;

/// 读取俱乐部自有球队及关联球队中的全部真实球员，跳过虚拟球员。
pub(crate) fn read_players(fm: &FmProcess, club: u64, today: Date) -> Result<Vec<Player>> {
    let mut teams = read_pointer_vector(
        fm,
        club,
        offsets::TEAMS_BEGIN,
        offsets::TEAMS_END,
        "俱乐部球队",
    )?;
    teams.extend(read_pointer_vector(
        fm,
        club,
        offsets::LINKED_TEAMS_BEGIN,
        offsets::LINKED_TEAMS_END,
        "关联球队",
    )?);
    let mut seen = HashSet::new();
    let mut players = Vec::new();
    for team in teams {
        for addr in read_pointer_vector(
            fm,
            team,
            offsets::PLAYERS_BEGIN,
            offsets::PLAYERS_END,
            "球队球员",
        )? {
            let Some(player) = read_player(fm, addr, today)? else {
                continue;
            };
            if !seen.insert(player.addr) {
                bail!(
                    "球员 {}（0x{:X}）在球队列表中重复出现",
                    player.name,
                    player.addr
                );
            }
            players.push(player);
        }
    }
    sort_players(&mut players);
    Ok(players)
}

/// 读取单个球员地址；虚拟球员返回 `None`，其他未知类别报错。
fn read_player(fm: &FmProcess, addr: u64, today: Date) -> Result<Option<Player>> {
    let vtable = read_u64(fm, addr)?;
    let shift = if vtable == fm.gp_base + offsets::PLAYER_VTABLE {
        0
    } else if vtable == fm.gp_base + offsets::PLAYER_COACH_VTABLE {
        offsets::PLAYER_COACH_SHIFT
    } else if vtable == fm.gp_base + offsets::VIRTUAL_PLAYER_VTABLE {
        return Ok(None);
    } else {
        bail!("球员 0x{addr:X} 的类别未识别：vtable=0x{vtable:X}");
    };
    let raw = read_bytes(fm, addr + shift, fm.schemas().player_struct_size)
        .map_err(|error| anyhow!("球员 0x{addr:X} 读取失败：{error}"))?;
    let name = read_player_name(fm, &raw).ok_or_else(|| anyhow!("球员 0x{addr:X} 缺少姓名"))?;
    // 球员部分（CA/PA、位置）不后移，直接从对象开头读取。
    let ca = read_u16(fm, addr + offsets::CA_OFFSET)?;
    let pa = read_u16(fm, addr + offsets::PA_OFFSET)?;
    let positions = read_positions(fm, addr)?;
    let dob_start = offsets::DOB_OFFSET as usize;
    let dob = raw
        .get(dob_start..dob_start + 4)
        .ok_or_else(|| anyhow!("球员 0x{addr:X} 缺少生日"))?;
    let dob_day = u16::from_le_bytes([dob[0], dob[1]]) & 0x1FF;
    let dob_year = u16::from_le_bytes([dob[2], dob[3]]);
    let dob = calendar_date(GameDate {
        day: dob_day,
        year: dob_year,
    })
    .map_err(|error| anyhow!("球员 0x{addr:X} 生日无效：{error}"))?;
    let age = decimal_age(dob, today)
        .map_err(|error| anyhow!("球员 0x{addr:X} 年龄计算失败：{error}"))?;
    Ok(Some(Player {
        addr,
        name,
        positions,
        ca,
        pa,
        age,
    }))
}

/// 读取各位置熟悉度（1-20），仅保留 15 及以上的熟练位置，按熟悉度降序返回缩写。
fn read_positions(fm: &FmProcess, addr: u64) -> Result<Vec<String>> {
    let mut positions = Vec::new();
    for (index, &(label, offset)) in offsets::POSITIONS.iter().enumerate() {
        let familiarity = read_u8(fm, addr + offset)?;
        if familiarity >= 15 {
            positions.push((familiarity, index, label));
        }
    }
    positions.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    Ok(positions
        .into_iter()
        .map(|(_, _, label)| label.to_string())
        .collect())
}

/// 将游戏内日期（年内第几天）转换为日历日期；日期无效时报错。
pub(crate) fn calendar_date(date: GameDate) -> Result<Date> {
    Date::from_ordinal_date(i32::from(date.year), date.day)
        .map_err(|error| anyhow!("日期无效（{} 年第 {} 天）：{error}", date.year, date.day))
}

/// 检查月份变化：同月返回 `Ok(false)`，恰好下个月返回 `Ok(true)`
/// （含 12 月到次年 1 月），其他变化报错。
pub(crate) fn month_advanced(previous: Date, current: Date) -> Result<bool> {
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

/// 计算保留一位小数的年龄：出生至今的天数除以 365.25，向下截断到一位小数。
fn decimal_age(dob: Date, today: Date) -> Result<f64> {
    if dob > today {
        bail!("生日晚于游戏日期");
    }
    let days = today.to_julian_day() - dob.to_julian_day();
    Ok(((days as f64 / 365.25) * 10.0).floor() / 10.0)
}

#[cfg(test)]
mod tests;
