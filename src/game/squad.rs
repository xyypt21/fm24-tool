//! 从所控俱乐部的全部球队读取球员信息。

use std::collections::HashSet;

use anyhow::{Result, anyhow, bail};

use super::memory::{read_bytes, read_pointer_vector, read_u8, read_u16, read_u64};
use super::offsets;
use super::{Player, sort_players};
use crate::game_date::{GameDate, age_on};
use crate::player::read_player_name;
use crate::process::FmProcess;

/// 读取俱乐部自有球队及关联球队中的全部真实球员，跳过虚拟球员。
pub(crate) fn read_players(fm: &FmProcess, club: u64) -> Result<Vec<Player>> {
    let today = fm.game_date().ok_or_else(|| anyhow!("无法读取游戏日期"))?;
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
fn read_player(fm: &FmProcess, addr: u64, today: GameDate) -> Result<Option<Player>> {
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
    let age = age_in_years((dob_day, dob_year), today)
        .ok_or_else(|| anyhow!("球员 0x{addr:X} 生日无效"))?;
    Ok(Some(Player {
        addr,
        name,
        positions,
        ca,
        pa,
        age,
    }))
}

/// 计算保留一位小数的年龄：整岁加当前生日年内已过时间占比，向下取到一位小数。
fn age_in_years(dob: (u16, u16), today: GameDate) -> Option<f32> {
    let completed = age_on(dob, today)?;
    let (month, day) = month_day(dob.0, dob.1)?;
    let today_ordinal = today.day & 0x1FF;
    let birthday_this_year = day_of_year(month, day, today.year);
    let last_year = if today_ordinal >= birthday_this_year {
        today.year
    } else {
        today.year.checked_sub(1)?
    };
    let next_year = last_year.checked_add(1)?;
    let last = day_number(last_year, day_of_year(month, day, last_year));
    let next = day_number(next_year, day_of_year(month, day, next_year));
    let current = day_number(today.year, today_ordinal);
    let elapsed = current - last;
    let total = next - last;
    if elapsed < 0 || total <= 0 {
        return None;
    }
    let tenths = (elapsed * 10 / total) as u16;
    Some((u16::from(completed) * 10 + tenths) as f32 / 10.0)
}

/// 将一年中的第几天（1 起）拆成公历月日。
fn month_day(day: u16, year: u16) -> Option<(u8, u8)> {
    let mut remaining = day & 0x1FF;
    if remaining == 0 {
        return None;
    }
    for (index, length) in month_lengths(year).into_iter().enumerate() {
        if remaining <= length {
            return Some((index as u8 + 1, remaining as u8));
        }
        remaining -= length;
    }
    None
}

/// 将公历月日转成一年中的第几天（1 起）；非闰年 2 月 29 日按 3 月 1 日计。
fn day_of_year(month: u8, day: u8, year: u16) -> u16 {
    let before: u16 = month_lengths(year)
        .into_iter()
        .take(usize::from(month) - 1)
        .sum();
    before + u16::from(day)
}

fn month_lengths(year: u16) -> [u16; 12] {
    let leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    [
        31,
        if leap { 29 } else { 28 },
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ]
}

/// 公历日期的绝对日序，用于跨年计算天数差。
fn day_number(year: u16, ordinal: u16) -> i64 {
    let previous = i64::from(year) - 1;
    365 * previous + previous / 4 - previous / 100 + previous / 400 + i64::from(ordinal) - 1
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

#[cfg(test)]
mod tests;
