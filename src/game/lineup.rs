//! 按球队位置设置筛选球员，生成位置表。

use anyhow::Result;

use crate::model::{Player, PositionTableRow};
use crate::settings::{Settings, parse_team_positions};

/// 判断球员是否熟悉指定位置。
fn can_play(player: &Player, position: &str) -> bool {
    player.positions.split('/').any(|item| item == position)
}

/// 按球队位置设置选出每行球员：全部球员先按预期 CA 降序、预期 PA 降序、姓名升序排序；
/// 依次处理各位置，先从剩余且能踢该位置的球员中取 `空位数 - 1` 名，
/// 再从该位置剩余球员中取预期 PA 最高的一名。已选中的球员不再参与后续位置。
pub(crate) fn build_position_table(
    players: &[Player],
    settings: &Settings,
) -> Result<Vec<PositionTableRow>> {
    let formation = parse_team_positions(&settings.team_positions)?;
    let mut remaining: Vec<&Player> = players.iter().collect();
    remaining.sort_by(|a, b| {
        b.expected_ca
            .cmp(&a.expected_ca)
            .then_with(|| b.expected_pa.cmp(&a.expected_pa))
            .then_with(|| a.name.cmp(&b.name))
    });
    let mut rows = Vec::with_capacity(formation.len());
    for (position, count) in formation {
        let slots = if position == "GK" {
            2
        } else {
            usize::from(count) * 2 + 2
        };
        let mut selected = Vec::with_capacity(slots);
        for _ in 0..slots.saturating_sub(1) {
            let Some(index) = remaining
                .iter()
                .position(|player| can_play(player, &position))
            else {
                break;
            };
            selected.push(remaining.remove(index).clone());
        }
        if let Some(index) = remaining
            .iter()
            .enumerate()
            .filter(|(_, player)| can_play(player, &position))
            .max_by(|(_, a), (_, b)| {
                a.expected_pa
                    .cmp(&b.expected_pa)
                    .then_with(|| a.expected_ca.cmp(&b.expected_ca))
                    .then_with(|| b.name.cmp(&a.name))
            })
            .map(|(index, _)| index)
        {
            selected.push(remaining.remove(index).clone());
        }
        rows.push(PositionTableRow {
            position,
            slots,
            players: selected,
        });
    }
    Ok(rows)
}

#[cfg(test)]
mod tests;
