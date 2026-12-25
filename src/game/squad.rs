//! 从所控俱乐部的全部球队读取球员信息。

use std::collections::HashSet;

use anyhow::{Result, anyhow, bail};
use time::Date;

use super::memory::{read_bytes, read_pointer_vector, read_u64};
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
    let Some(shift) = read_player_shift(fm, addr)? else {
        return Ok(None);
    };
    let size = offsets::PLAYER_STRUCT_SIZE as usize;
    let shift = shift as usize;
    // 从对象起点一次读够 `size + shift` 字节，再分别切出球员部分和人员信息块。
    let raw = read_bytes(fm, addr, size + shift)
        .map_err(|error| anyhow!("球员 0x{addr:X} 读取失败：{error}"))?;
    let player_raw = &raw[..size];
    let person_raw = &raw[shift..shift + size];
    let name =
        read_player_name(fm, person_raw).ok_or_else(|| anyhow!("球员 0x{addr:X} 缺少姓名"))?;
    let (ca, pa, positions) = read_ability_and_positions(player_raw);
    let dob = read_birth_date(person_raw)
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

/// 按 vtable 判断球员类别，返回结构体读取起点相对球员地址的位移；虚拟球员返回 `None`。
fn read_player_shift(fm: &FmProcess, addr: u64) -> Result<Option<u64>> {
    let vtable = read_u64(fm, addr)?;
    match vtable.checked_sub(fm.gp_base) {
        Some(offsets::PLAYER_VTABLE) => Ok(Some(0)),
        Some(offsets::PLAYER_COACH_VTABLE) => Ok(Some(offsets::PLAYER_COACH_SHIFT)),
        Some(offsets::VIRTUAL_PLAYER_VTABLE) => Ok(None),
        _ => bail!("球员 0x{addr:X} 的类别未识别：vtable=0x{vtable:X}"),
    }
}

/// 从球员部分读取 CA、PA 与位置熟悉度。
fn read_ability_and_positions(player_raw: &[u8]) -> (u16, u16, Vec<String>) {
    let decode_u16 =
        |offset: usize| u16::from_le_bytes([player_raw[offset], player_raw[offset + 1]]);
    let ca = decode_u16(offsets::CA_OFFSET as usize);
    let pa = decode_u16(offsets::PA_OFFSET as usize);
    let window = &player_raw
        [offsets::PLAYER_ATTRIBUTES_BEGIN as usize..offsets::PLAYER_ATTRIBUTES_END as usize];
    (ca, pa, read_positions(window))
}

/// 从人员信息块读取生日并换算为公历日期。
fn read_birth_date(person_raw: &[u8]) -> Result<Date> {
    let at = offsets::DOB_OFFSET as usize;
    let decode_u16 =
        |offset: usize| u16::from_le_bytes([person_raw[offset], person_raw[offset + 1]]);
    calendar_date(GameDate {
        day: decode_u16(at) & 0x1FF,
        year: decode_u16(at + 2),
    })
}

/// 从属性窗口解析各位置熟悉度（1-20），仅保留 15 及以上的熟练位置，按熟悉度降序返回缩写。
///
/// 输入必须从 `PLAYER_ATTRIBUTES_BEGIN` 开始，长度至少覆盖 `PLAYER_ATTRIBUTES_END`。
fn read_positions(window: &[u8]) -> Vec<String> {
    let mut positions = Vec::new();
    for (index, &(label, offset)) in offsets::POSITIONS.iter().enumerate() {
        let familiarity = window[(offset - offsets::PLAYER_ATTRIBUTES_BEGIN) as usize];
        if familiarity >= 15 {
            positions.push((familiarity, index, label));
        }
    }
    positions.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    positions
        .into_iter()
        .map(|(_, _, label)| label.to_string())
        .collect()
}

/// 将游戏内日期（年内第几天）转换为日历日期；日期无效时报错。
pub(crate) fn calendar_date(date: GameDate) -> Result<Date> {
    Date::from_ordinal_date(i32::from(date.year), date.day)
        .map_err(|error| anyhow!("日期无效（{} 年第 {} 天）：{error}", date.year, date.day))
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
