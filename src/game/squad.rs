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
    let vtable = read_u64(fm, addr)?;
    let shift = match vtable.checked_sub(fm.gp_base) {
        Some(offsets::PLAYER_VTABLE) => 0,
        Some(offsets::PLAYER_COACH_VTABLE) => offsets::PLAYER_COACH_SHIFT,
        Some(offsets::VIRTUAL_PLAYER_VTABLE) => return Ok(None),
        _ => bail!("球员 0x{addr:X} 的类别未识别：vtable=0x{vtable:X}"),
    };
    let raw = read_bytes(fm, addr + shift, offsets::PLAYER_STRUCT_SIZE as usize)
        .map_err(|error| anyhow!("球员 0x{addr:X} 读取失败：{error}"))?;
    let name = read_player_name(fm, &raw).ok_or_else(|| anyhow!("球员 0x{addr:X} 缺少姓名"))?;
    // 球员部分（CA/PA、位置）不后移，但在 `raw` 的读取范围内，直接从 `raw` 切片解析。
    let attribute_start = offsets::PLAYER_ATTRIBUTES_BEGIN
        .checked_sub(shift)
        .ok_or_else(|| anyhow!("球员 0x{addr:X} 的属性区间位于读取起点之前"))?
        as usize;
    let attribute_len =
        (offsets::PLAYER_ATTRIBUTES_END - offsets::PLAYER_ATTRIBUTES_BEGIN) as usize;
    let attributes = raw
        .get(attribute_start..attribute_start + attribute_len)
        .ok_or_else(|| anyhow!("球员 0x{addr:X} 缺少能力与位置字段"))?;
    let attribute_at = |offset: u64| (offset - offsets::PLAYER_ATTRIBUTES_BEGIN) as usize;
    let ca_at = attribute_at(offsets::CA_OFFSET);
    let ca = u16::from_le_bytes([attributes[ca_at], attributes[ca_at + 1]]);
    let pa_at = attribute_at(offsets::PA_OFFSET);
    let pa = u16::from_le_bytes([attributes[pa_at], attributes[pa_at + 1]]);
    let positions = read_positions(attributes);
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

/// 从连续区间解析各位置熟悉度（1-20），仅保留 15 及以上的熟练位置，按熟悉度降序返回缩写。
fn read_positions(attributes: &[u8]) -> Vec<String> {
    let mut positions = Vec::new();
    for (index, &(label, offset)) in offsets::POSITIONS.iter().enumerate() {
        let familiarity = attributes[(offset - offsets::PLAYER_ATTRIBUTES_BEGIN) as usize];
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
