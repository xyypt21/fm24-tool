//! 按位置挑选球员组成候选阵容。
//!
//! 阵型包含 11 个位置：1GK、1DL、2DC、1DR、2DM、1AML、1AMC、1AMR、1ST。
//! 门将固定 2 个空位，其他位置空位数为人数 * 2 + 2；
//! 每个位置先选预期 CA 最高的球员（门将 1 人、其他位置 2 * 首发人数 人），
//! 再从剩余球员中选满预期 PA 最高的球员（门将 1 人、其他位置 2 人）。

use std::collections::HashSet;

use serde::Serialize;

use super::{AGE_90, Player};

/// 阵型位置及该位置的首发人数。
const LINEUP_POSITIONS: [(&str, usize); 9] = [
    ("GK", 1),
    ("DL", 1),
    ("DC", 2),
    ("DR", 1),
    ("DM", 2),
    ("AML", 1),
    ("AMC", 1),
    ("AMR", 1),
    ("ST", 1),
];

/// 阵容中的一名球员，位置显示为场上位置加序号，例如 `DC1`。
#[derive(Clone, Debug, Serialize)]
pub(crate) struct LineupPlayer {
    pub(crate) position: String,
    #[serde(flatten)]
    pub(crate) player: Player,
}

/// 一个位置的平均预期 PA 及其与阵容平均预期 PA 的差值。
#[derive(Clone, Debug, Serialize)]
pub(crate) struct PositionDifference {
    pub(crate) position: String,
    pub(crate) average_pa_expected: f64,
    pub(crate) difference: f64,
}

/// 按位置从全部球员中挑选候选阵容，结果按位置顺序排列；同一球员可出现在多个位置。
pub(crate) fn build_lineup(players: &[Player]) -> Vec<LineupPlayer> {
    LINEUP_POSITIONS
        .iter()
        .flat_map(|&(position, count)| {
            let slots = if position == "GK" { 2 } else { count * 2 + 2 };
            let ca_slots = if position == "GK" { 1 } else { count * 2 };
            let mut candidates: Vec<&Player> = players
                .iter()
                .filter(|player| {
                    !player.loaned_out && player.positions.iter().any(|p| p == position)
                })
                .collect();
            let mut picked = Vec::with_capacity(candidates.len().min(slots));
            while picked.len() < slots && !candidates.is_empty() {
                let by_ca = picked.len() < ca_slots;
                let index = candidates
                    .iter()
                    .enumerate()
                    .min_by(|(_, a), (_, b)| {
                        if by_ca {
                            b.ca_expected
                                .cmp(&a.ca_expected)
                                .then_with(|| b.pa_expected.cmp(&a.pa_expected))
                                .then_with(|| a.name.cmp(&b.name))
                        } else {
                            b.pa_expected
                                .cmp(&a.pa_expected)
                                .then_with(|| b.ca_expected.cmp(&a.ca_expected))
                                .then_with(|| a.name.cmp(&b.name))
                        }
                    })
                    .map(|(index, _)| index)
                    .expect("候选列表非空");
                picked.push(candidates.remove(index));
            }
            picked
                .into_iter()
                .enumerate()
                .map(move |(index, player)| LineupPlayer {
                    position: format!("{position}{}", index + 1),
                    player: player.clone(),
                })
        })
        .collect()
}

/// 计算每个位置候选阵容球员的平均预期 PA 与去重后阵容整体平均预期 PA 的差值，
/// 按差值升序排列；没有球员的位置省略。
pub(crate) fn position_differences(lineup: &[LineupPlayer]) -> Vec<PositionDifference> {
    let mut seen = HashSet::new();
    let mut all_sum = 0u64;
    let mut all_count = 0usize;
    for entry in lineup
        .iter()
        .filter(|entry| !entry.player.loaned_out && seen.insert(entry.player.addr))
    {
        all_sum += u64::from(entry.player.pa_expected);
        all_count += 1;
    }
    if all_count == 0 {
        return Vec::new();
    }
    let overall_average = all_sum as f64 / all_count as f64;
    let mut differences: Vec<PositionDifference> = LINEUP_POSITIONS
        .iter()
        .filter_map(|&(position, _)| {
            let values: Vec<u16> = lineup
                .iter()
                .filter(|entry| {
                    !entry.player.loaned_out
                        && entry
                            .position
                            .trim_end_matches(|c: char| c.is_ascii_digit())
                            == position
                })
                .map(|entry| entry.player.pa_expected)
                .collect();
            if values.is_empty() {
                return None;
            }
            let sum: u64 = values.iter().map(|&value| u64::from(value)).sum();
            let average = sum as f64 / values.len() as f64;
            Some(PositionDifference {
                position: position.to_string(),
                average_pa_expected: average,
                difference: average - overall_average,
            })
        })
        .collect();
    differences.sort_by(|a, b| a.difference.total_cmp(&b.difference));
    differences
}

/// 找出待卖球员：达到 `AGE_90` 且预期 PA 低于候选阵容最低预期 PA 的球员；
/// 排除租借在外的球员，结果按年龄降序排列；候选阵容为空时没有待卖球员。
pub(crate) fn find_sell_players(players: &[Player], lineup: &[LineupPlayer]) -> Vec<Player> {
    let Some(min_pa_expected) = lineup
        .iter()
        .filter(|entry| !entry.player.loaned_out)
        .map(|entry| entry.player.pa_expected)
        .min()
    else {
        return Vec::new();
    };
    let mut sell_players: Vec<Player> = players
        .iter()
        .filter(|player| {
            !player.loaned_out && player.age >= AGE_90 && player.pa_expected < min_pa_expected
        })
        .cloned()
        .collect();
    sell_players.sort_by(|a, b| b.age.total_cmp(&a.age));
    sell_players
}

#[cfg(test)]
mod tests;
