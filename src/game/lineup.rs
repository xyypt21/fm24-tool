//! 按球队位置设置筛选球员，生成位置表。

use anyhow::Result;

use super::POSITION_FIELDS;
use crate::model::{Player, PositionTableRow};
use crate::settings::{Settings, validate_team_positions};

/// 判断球员是否熟悉指定位置。
fn can_play(player: &Player, position: &str) -> bool {
    player.positions.split('/').any(|item| item == position)
}

/// 按球队位置设置选出每行球员：各位置独立筛选，球员可以出现在多个位置行；
/// 对每个位置，从全部能踢该位置的球员中按预期 CA 降序、预期 PA 降序、姓名升序
/// 取 `空位数 - 1` 名，再从该位置剩余球员中取预期 PA 最高的一名。
pub(crate) fn build_position_table(
    players: &[Player],
    settings: &Settings,
) -> Result<Vec<PositionTableRow>> {
    validate_team_positions(&settings.team_positions)?;
    let mut rows = Vec::new();
    for &(_, position) in POSITION_FIELDS.iter() {
        let count = settings.team_positions.get(position).copied().unwrap_or(0);
        if count == 0 {
            continue;
        }
        let slots = if position == "GK" {
            2
        } else {
            usize::from(count) * 2 + 2
        };
        let mut eligible: Vec<&Player> = players
            .iter()
            .filter(|player| can_play(player, position))
            .collect();
        eligible.sort_by(|a, b| {
            b.expected_ca
                .cmp(&a.expected_ca)
                .then_with(|| b.expected_pa.cmp(&a.expected_pa))
                .then_with(|| a.name.cmp(&b.name))
        });
        let primary_count = slots.saturating_sub(1);
        let mut selected: Vec<Player> = eligible
            .iter()
            .take(primary_count)
            .map(|player| (*player).clone())
            .collect();
        if let Some(best) = eligible.iter().skip(primary_count).max_by(|a, b| {
            a.expected_pa
                .cmp(&b.expected_pa)
                .then_with(|| a.expected_ca.cmp(&b.expected_ca))
                .then_with(|| b.name.cmp(&a.name))
        }) {
            selected.push((*best).clone());
        }
        if selected.is_empty() {
            rows.push(PositionTableRow {
                position: position.to_string(),
                slots,
                name: String::new(),
                age: 0.0,
                expected_ca: 0,
                expected_pa: 0,
            });
            continue;
        }
        for player in selected {
            rows.push(PositionTableRow {
                position: position.to_string(),
                slots,
                name: player.name,
                age: player.age,
                expected_ca: player.expected_ca,
                expected_pa: player.expected_pa,
            });
        }
    }
    Ok(rows)
}

#[cfg(test)]
mod tests;
