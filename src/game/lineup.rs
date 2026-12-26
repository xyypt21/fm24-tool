//! 按位置挑选球员组成候选阵容。
//!
//! 阵型包含 11 个位置：1GK、1DL、2DC、1DR、2DM、1AML、1AMC、1AMR、1ST。
//! 门将固定 2 个空位，其他位置空位数为人数 * 2 + 2；
//! 每个位置先选预期 CA 最高的球员（门将 1 人、其他位置 2 * 首发人数 人），
//! 再从剩余球员中选满预期 PA 最高的球员（门将 1 人、其他位置 2 人）。

use std::cmp::Reverse;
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

/// 一个位置低于阵容预期 PA 阈值的差值合计。
#[derive(Clone, Debug, Serialize)]
pub(crate) struct LineupDeficit {
    pub(crate) position: String,
    pub(crate) deficit: u32,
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

/// 统计阵容中各位置的预期 PA 缺口，返回阈值与差值列表：
/// 先对未租借在外的阵容球员按地址去重，取预期 PA 升序后最低 20% 的最后一个值并加 1 作为阈值；
/// 每个位置累加低于阈值的球员的 `阈值 - 预期 PA`，按合计降序返回，合计为 0 的位置省略。
pub(crate) fn lineup_deficits(lineup: &[LineupPlayer]) -> (u16, Vec<LineupDeficit>) {
    let mut seen = HashSet::new();
    let mut expected: Vec<u16> = lineup
        .iter()
        .filter(|entry| !entry.player.loaned_out && seen.insert(entry.player.addr))
        .map(|entry| entry.player.pa_expected)
        .collect();
    if expected.is_empty() {
        return (0, Vec::new());
    }
    expected.sort_unstable();
    let threshold = expected[(expected.len() * 20 / 100).saturating_sub(1)].saturating_add(1);
    let mut deficits: Vec<LineupDeficit> = LINEUP_POSITIONS
        .iter()
        .filter_map(|&(position, _)| {
            let deficit: u32 = lineup
                .iter()
                .filter(|entry| {
                    !entry.player.loaned_out
                        && entry
                            .position
                            .trim_end_matches(|c: char| c.is_ascii_digit())
                            == position
                })
                .map(|entry| u32::from(threshold.saturating_sub(entry.player.pa_expected)))
                .sum();
            (deficit > 0).then(|| LineupDeficit {
                position: position.to_string(),
                deficit,
            })
        })
        .collect();
    deficits.sort_by_key(|entry| Reverse(entry.deficit));
    (threshold, deficits)
}

/// 找出待卖球员：达到 `AGE_90`、预期 PA 低于阈值且不在候选阵容中的球员；
/// 排除租借在外的球员，结果按年龄降序排列。
pub(crate) fn find_sell_players(
    players: &[Player],
    lineup: &[LineupPlayer],
    threshold: u16,
) -> Vec<Player> {
    let in_lineup: HashSet<u64> = lineup.iter().map(|entry| entry.player.addr).collect();
    let mut sell_players: Vec<Player> = players
        .iter()
        .filter(|player| {
            if player.loaned_out || in_lineup.contains(&player.addr) {
                return false;
            }
            player.age >= AGE_90 && player.pa_expected < threshold
        })
        .cloned()
        .collect();
    sell_players.sort_by(|a, b| b.age.total_cmp(&a.age));
    sell_players
}

#[cfg(test)]
mod tests;
