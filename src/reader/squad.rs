//! 俱乐部下属球队及球员读取。

use std::collections::HashSet;

use anyhow::{Result, anyhow, bail};

use super::read_pointer_vector;
use crate::game_date::GameDate;
use crate::model::Player;
use crate::offsets::Offsets;
use crate::process::FmProcess;

/// 读取指定地址的 u16。
fn read_u16(fm: &FmProcess, addr: u64) -> Result<u16> {
    let buf = fm.read_bytes(addr, 2).map_err(anyhow::Error::msg)?;
    Ok(u16::from_le_bytes([buf[0], buf[1]]))
}

/// 计算保留一位小数的年龄：年数差加上年内天数差占一年的比例。
///
/// 直接用「年内第几天」相减，一年统一按 366 天算，不判断闰年和该年
/// 天数。生日未到时天数差为负，结果自然落在上一岁。闰年最多带来约
/// 2 天误差，对保留一位小数（约 36 天）的显示没有影响。结果向下
/// 截断，生日前不会提前进位成整岁。
fn decimal_age(dob_day: u16, dob_year: u16, today: GameDate) -> Result<f64> {
    let years = i64::from(today.year) - i64::from(dob_year);
    let days = i64::from(today.day) - i64::from(dob_day);
    if years < 0 {
        bail!("生日晚于游戏日期");
    }

    let age = years as f64 + days as f64 / 366.0;
    // 向下截断到一位小数，避免生日前被四舍五入成整岁。
    Ok((age * 10.0).floor() / 10.0)
}

/// 按对象 vtable 判断球员类别，返回人员信息块偏移。
///
/// 普通球员（`ACTUAL_PLAYER`）无偏移；球员兼职员
/// （`ACTUAL_PLAYER_AND_NON_PLAYER`）在球员部分之后多出职员数据，人员信息块
/// 整体后移，偏移量见配置。虚拟球员（`VIRTUAL_PLAYER`）是无真实数据的占位
/// 对象，返回 `None` 表示跳过；其余未知类别报错。
fn person_shift(fm: &FmProcess, addr: u64, offsets: &Offsets) -> Result<Option<u64>> {
    let vtable = fm.read_u64(addr).map_err(anyhow::Error::msg)?;
    let is = |rva: u64| fm.gp_base.checked_add(rva) == Some(vtable);
    if is(offsets.player_vtable) {
        Ok(Some(0))
    } else if is(offsets.player_coach_vtable) {
        Ok(Some(offsets.player_coach_shift))
    } else if is(offsets.virtual_player_vtable) {
        Ok(None)
    } else {
        bail!("球员 0x{addr:X} 的类别未识别：vtable=0x{vtable:X}")
    }
}

/// 读取指定球队球员指针数组中的球员信息。
fn read_team_players(fm: &FmProcess, team: u64, offsets: &Offsets) -> Result<Vec<Player>> {
    let addresses = read_pointer_vector(
        fm,
        team,
        offsets.players_begin,
        offsets.players_end,
        "球队球员",
    )?;

    let schema = fm.schemas();
    let ca_offset = schema
        .offset_of("p_ca")
        .ok_or_else(|| anyhow!("p_ca 未映射"))? as u64;
    let pa_offset = schema
        .offset_of("p_pa")
        .ok_or_else(|| anyhow!("p_pa 未映射"))? as u64;
    let dob_offset = schema
        .offset_of("p_dob")
        .ok_or_else(|| anyhow!("p_dob 未映射"))?;
    let today = fm
        .game_date()
        .ok_or_else(|| anyhow!("无法读取游戏内日期"))?;

    let mut players = Vec::with_capacity(addresses.len());
    for addr in addresses {
        let Some(shift) = person_shift(fm, addr, offsets)? else {
            continue;
        };
        // 人员信息块整体后移的类别直接从后移后的地址读取，字段仍按 schema 偏移解析。
        let raw = fm
            .read_bytes(addr + shift, fm.schemas().player_struct_size)
            .map_err(|e| anyhow!("球员 0x{addr:X} 读取失败：{e}"))?;
        let name = crate::player::read_player_name(fm, &raw)
            .ok_or_else(|| anyhow!("球员 0x{addr:X} 缺少姓名"))?;
        // 球员部分（CA/PA）不后移，直接从对象开头读取。
        let ca = read_u16(fm, addr + ca_offset)?;
        let pa = read_u16(fm, addr + pa_offset)?;
        let dob = raw
            .get(dob_offset..dob_offset + 4)
            .ok_or_else(|| anyhow!("球员 0x{addr:X} 缺少生日"))?;
        let dob_day = u16::from_le_bytes([dob[0], dob[1]]) & 0x1FF;
        let dob_year = u16::from_le_bytes([dob[2], dob[3]]);
        let age = decimal_age(dob_day, dob_year, today)
            .map_err(|e| anyhow!("球员 0x{addr:X} 年龄计算失败：{e}"))?;
        players.push(Player::new(addr, shift, name, ca, pa, age)?);
    }
    Ok(players)
}

/// 读取俱乐部自有球队及关联球队（二队/B 队）的球员并合并，按 CA 降序排列。
///
/// 球员可能同时出现在多支球队中，按地址去重。
pub(crate) fn read_club_players(
    fm: &FmProcess,
    club: u64,
    offsets: &Offsets,
) -> Result<Vec<Player>> {
    let mut teams = read_pointer_vector(
        fm,
        club,
        offsets.teams_begin,
        offsets.teams_end,
        "俱乐部球队",
    )?;
    teams.extend(read_pointer_vector(
        fm,
        club,
        offsets.linked_teams_begin,
        offsets.linked_teams_end,
        "关联球队",
    )?);

    let mut seen = HashSet::new();
    let mut players = Vec::new();
    for team in teams {
        for player in read_team_players(fm, team, offsets)? {
            // 一线队与二队可能有重叠球员，按地址去重。
            if seen.insert(player.addr) {
                players.push(player);
            }
        }
    }

    players.sort_by(|a, b| b.ca().cmp(&a.ca()).then_with(|| a.name.cmp(&b.name)));
    Ok(players)
}

#[cfg(test)]
mod tests;
