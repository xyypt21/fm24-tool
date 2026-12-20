//! 俱乐部下属球队及球员读取。

use std::collections::HashSet;

use anyhow::{Result, anyhow, bail};

use super::date::{calendar_date, decimal_age};
use super::memory::{
    lookup_schema_offset, read_bytes, read_pointer_vector, read_u8, read_u16, read_u64,
};
use crate::game_date::GameDate;
use crate::model::{Player, RuntimeSettings, sort_players};
use crate::offsets::{
    LINKED_TEAMS_BEGIN, LINKED_TEAMS_END, PLAYER_COACH_SHIFT, PLAYER_COACH_VTABLE, PLAYER_VTABLE,
    PLAYERS_BEGIN, PLAYERS_END, TEAMS_BEGIN, TEAMS_END, VIRTUAL_PLAYER_VTABLE,
};
use crate::process::FmProcess;
use time::Date;

/// 上游 schema 中的 15 个位置字段：字段键与显示缩写，顺序固定用于同熟悉度排序。
pub(crate) const POSITION_FIELDS: [(&str, &str); 15] = [
    ("pos_gk", "GK"),
    ("pos_sw", "SW"),
    ("pos_dl", "DL"),
    ("pos_dc", "DC"),
    ("pos_dr", "DR"),
    ("pos_dm", "DM"),
    ("pos_ml", "ML"),
    ("pos_mc", "MC"),
    ("pos_mr", "MR"),
    ("pos_aml", "AML"),
    ("pos_amc", "AMC"),
    ("pos_amr", "AMR"),
    ("pos_st", "ST"),
    ("pos_wbl", "WBL"),
    ("pos_wbr", "WBR"),
];

/// 读取球员各位置的熟悉度（1-20），仅保留 15 及以上的熟练位置，按熟悉度降序返回缩写。
fn read_positions(fm: &FmProcess, addr: u64) -> Result<Vec<String>> {
    let mut positions = Vec::new();
    for (index, &(key, label)) in POSITION_FIELDS.iter().enumerate() {
        let offset = lookup_schema_offset(fm, key)? as u64;
        let familiarity = read_u8(fm, addr + offset)?;
        if familiarity >= 15 {
            positions.push((familiarity, index, label));
        }
    }
    positions.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    Ok(positions
        .iter()
        .map(|&(_, _, label)| label.to_string())
        .collect())
}

/// 按对象 vtable 判断球员类别，返回人员信息块偏移。
///
/// 普通球员（`ACTUAL_PLAYER`）无偏移；球员兼职员
/// （`ACTUAL_PLAYER_AND_NON_PLAYER`）在球员部分之后多出职员数据，人员信息块
/// 整体后移，偏移量见 `PLAYER_COACH_SHIFT`。虚拟球员（`VIRTUAL_PLAYER`）是无真实数据的占位
/// 对象，返回 `None` 表示跳过；其余未知类别报错。
fn read_person_shift(fm: &FmProcess, addr: u64) -> Result<Option<u64>> {
    let vtable = read_u64(fm, addr)?;
    let is = |rva: u64| fm.gp_base.checked_add(rva) == Some(vtable);
    if is(PLAYER_VTABLE) {
        Ok(Some(0))
    } else if is(PLAYER_COACH_VTABLE) {
        Ok(Some(PLAYER_COACH_SHIFT))
    } else if is(VIRTUAL_PLAYER_VTABLE) {
        Ok(None)
    } else {
        bail!("球员 0x{addr:X} 的类别未识别：vtable=0x{vtable:X}")
    }
}

/// 读取指定球队球员指针数组中的原始球员信息，并按设置计算成长派生值。
fn read_team_players(
    fm: &FmProcess,
    team: u64,
    today: Date,
    settings: &RuntimeSettings,
) -> Result<Vec<Player>> {
    let addresses = read_pointer_vector(fm, team, PLAYERS_BEGIN, PLAYERS_END, "球队球员")?;

    let ca_offset = lookup_schema_offset(fm, "p_ca")? as u64;
    let pa_offset = lookup_schema_offset(fm, "p_pa")? as u64;
    let dob_offset = lookup_schema_offset(fm, "p_dob")?;
    let mut players = Vec::with_capacity(addresses.len());
    for addr in addresses {
        let Some(shift) = read_person_shift(fm, addr)? else {
            continue;
        };
        // 人员信息块整体后移的类别直接从后移后的地址读取，字段仍按 schema 偏移解析。
        let raw = read_bytes(fm, addr + shift, fm.schemas().player_struct_size)
            .map_err(|e| anyhow!("球员 0x{addr:X} 读取失败：{e}"))?;
        let name = crate::player::read_player_name(fm, &raw)
            .ok_or_else(|| anyhow!("球员 0x{addr:X} 缺少姓名"))?;
        // 球员部分（CA/PA）不后移，直接从对象开头读取。
        let ca = read_u16(fm, addr + ca_offset)?;
        let pa = read_u16(fm, addr + pa_offset)?;
        let positions = read_positions(fm, addr)?;
        let dob = raw
            .get(dob_offset..dob_offset + 4)
            .ok_or_else(|| anyhow!("球员 0x{addr:X} 缺少生日"))?;
        let dob_day = u16::from_le_bytes([dob[0], dob[1]]) & 0x1FF;
        let dob_year = u16::from_le_bytes([dob[2], dob[3]]);
        let dob = calendar_date(GameDate {
            day: dob_day,
            year: dob_year,
        })
        .map_err(|e| anyhow!("球员 0x{addr:X} 生日无效：{e}"))?;
        let age =
            decimal_age(dob, today).map_err(|e| anyhow!("球员 0x{addr:X} 年龄计算失败：{e}"))?;
        players.push(Player::new(
            addr,
            name,
            positions,
            ca,
            pa,
            age,
            settings.get_settings(),
        )?);
    }
    Ok(players)
}

/// 读取俱乐部自有球队及关联球队（二队/B 队）的球员并合并，按 CA 降序排列。
///
/// 同一球员不应在球队列表中重复出现；出现重复地址时报错。
pub(crate) fn read_club_players(
    fm: &FmProcess,
    club: u64,
    today: Date,
    settings: &RuntimeSettings,
) -> Result<Vec<Player>> {
    let mut teams = read_pointer_vector(fm, club, TEAMS_BEGIN, TEAMS_END, "俱乐部球队")?;
    teams.extend(read_pointer_vector(
        fm,
        club,
        LINKED_TEAMS_BEGIN,
        LINKED_TEAMS_END,
        "关联球队",
    )?);

    let mut seen = HashSet::new();
    let mut players = Vec::new();
    for team in teams {
        for player in read_team_players(fm, team, today, settings)? {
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
