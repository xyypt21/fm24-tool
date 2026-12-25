//! 按位置挑选球员组成候选阵容。
//!
//! 阵型包含 11 个位置：1GK、1DL、2DC、1DR、2DM、1AML、1AMC、1AMR、1ST。
//! 门将固定 2 个空位，其他位置空位数为人数 * 2 + 2；
//! 每个位置先按预期 CA 挑选“空位数 - 1”人，再从未选中球员中选预期 PA 最高的人。

use serde::Serialize;

use super::Player;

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

/// 单个位置的候选球员，按先预期 CA、后预期 PA 的顺序排列。
#[derive(Clone, Debug, Serialize)]
pub(crate) struct LineupColumn {
    pub(crate) position: String,
    pub(crate) players: Vec<String>,
}

/// 按位置从可提升球员中挑选候选阵容；同一球员可出现在多个位置。
pub(crate) fn build_lineup(players: &[Player]) -> Vec<LineupColumn> {
    LINEUP_POSITIONS
        .iter()
        .map(|&(position, count)| {
            let slots = if position == "GK" { 2 } else { count * 2 + 2 };
            let mut candidates: Vec<&Player> = players
                .iter()
                .filter(|player| player.positions.iter().any(|p| p == position))
                .collect();
            candidates.sort_by(|a, b| {
                b.ca_expected
                    .cmp(&a.ca_expected)
                    .then_with(|| b.pa_expected.cmp(&a.pa_expected))
                    .then_with(|| a.name.cmp(&b.name))
            });
            let split = candidates.len().min(slots - 1);
            let rest = candidates.split_off(split);
            let mut picked: Vec<String> = candidates
                .into_iter()
                .map(|player| player.name.clone())
                .collect();
            if let Some(best_pa) = rest.into_iter().max_by(|a, b| {
                a.pa_expected
                    .cmp(&b.pa_expected)
                    .then_with(|| a.ca_expected.cmp(&b.ca_expected))
                    .then_with(|| b.name.cmp(&a.name))
            }) {
                picked.push(best_pa.name.clone());
            }
            LineupColumn {
                position: position.to_string(),
                players: picked,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests;
