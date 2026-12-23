//! 从所控俱乐部的全部球队读取球员信息。

use std::collections::HashSet;

use anyhow::{Result, anyhow, bail};

use crate::core::{POSITION_FIELDS, Player, sort_players};
use crate::game_date::{GameDate, age_on};
use crate::player::read_player_name;
use crate::process::FmProcess;

use super::memory::{read_bytes, read_pointer_vector, read_u8, read_u16, read_u64};
use super::offsets::Offsets;

/// 读取俱乐部自有球队及关联球队中的全部真实球员，跳过虚拟球员。
pub(crate) fn read_players(fm: &FmProcess, club: u64, offsets: &Offsets) -> Result<Vec<Player>> {
    let today = fm.game_date().ok_or_else(|| anyhow!("无法读取游戏日期"))?;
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
        for addr in read_pointer_vector(
            fm,
            team,
            offsets.players_begin,
            offsets.players_end,
            "球队球员",
        )? {
            let Some(player) = read_player(fm, addr, today, offsets)? else {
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
fn read_player(
    fm: &FmProcess,
    addr: u64,
    today: GameDate,
    offsets: &Offsets,
) -> Result<Option<Player>> {
    let vtable = read_u64(fm, addr)?;
    let shift = if vtable == fm.gp_base + offsets.player_vtable {
        0
    } else if vtable == fm.gp_base + offsets.player_coach_vtable {
        offsets.player_coach_shift
    } else if vtable == fm.gp_base + offsets.virtual_player_vtable {
        return Ok(None);
    } else {
        bail!("球员 0x{addr:X} 的类别未识别：vtable=0x{vtable:X}");
    };
    let raw = read_bytes(fm, addr + shift, fm.schemas().player_struct_size)
        .map_err(|error| anyhow!("球员 0x{addr:X} 读取失败：{error}"))?;
    let name = read_player_name(fm, &raw).ok_or_else(|| anyhow!("球员 0x{addr:X} 缺少姓名"))?;
    // 球员部分（CA/PA、位置）不后移，直接从对象开头读取。
    let ca = read_u16(fm, addr + offsets.ca_offset)?;
    let pa = read_u16(fm, addr + offsets.pa_offset)?;
    let positions = read_positions(fm, addr, offsets)?;
    let dob_start = offsets.dob_offset as usize;
    let dob = raw
        .get(dob_start..dob_start + 4)
        .ok_or_else(|| anyhow!("球员 0x{addr:X} 缺少生日"))?;
    let dob_day = u16::from_le_bytes([dob[0], dob[1]]) & 0x1FF;
    let dob_year = u16::from_le_bytes([dob[2], dob[3]]);
    let age =
        age_on((dob_day, dob_year), today).ok_or_else(|| anyhow!("球员 0x{addr:X} 生日无效"))?;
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
fn read_positions(fm: &FmProcess, addr: u64, offsets: &Offsets) -> Result<Vec<String>> {
    let mut positions = Vec::new();
    for (index, &(_, label)) in POSITION_FIELDS.iter().enumerate() {
        let familiarity = read_u8(fm, addr + offsets.position_offsets[index])?;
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
