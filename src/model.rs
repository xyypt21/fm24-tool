//! 读取结果的数据结构。

use anyhow::{Result, bail};
use serde::Serialize;
use time::Date;

use crate::settings::Settings;

/// 球员姓名与能力值。
#[derive(Clone, Serialize)]
pub(crate) struct Player {
    /// 仅用于内部去重，不输出到接口。
    #[serde(skip)]
    pub(crate) addr: u64,
    pub(crate) name: String,
    pub(crate) positions: String,
    pub(crate) ca: u16,
    pub(crate) pa: u16,
    /// 按剩余成长年数（最多 1 年）估算的预期 CA。
    pub(crate) expected_ca: u16,
    /// 当前年龄对应的 CA 阈值，CA 提升不超过该值。
    pub(crate) ca_limit: u16,
    /// 按剩余成长年数（最多 3 年）估算的预期 PA，不超过 PA。
    pub(crate) expected_pa: u16,
    age: f64,
}

impl Player {
    /// 构造球员，要求 CA、PA 在 1-200 之间且 CA 不大于 PA，年龄在 10-60 岁之间；
    /// 同时按年龄与 PA 计算并记录 CA 阈值。
    pub(crate) fn new(
        addr: u64,
        name: String,
        positions: String,
        ca: u16,
        pa: u16,
        age: f64,
        settings: &Settings,
    ) -> Result<Self> {
        if !(1..=200).contains(&ca) || !(1..=200).contains(&pa) {
            bail!("球员 {name} 能力值超出范围：CA={ca}, PA={pa}");
        }
        if ca > pa {
            bail!("球员 {name} 的 CA 大于 PA：CA={ca}, PA={pa}");
        }
        if !(10.0..=60.0).contains(&age) {
            bail!("球员 {name} 年龄超出范围：{age:.1}");
        }
        let (expected_ca, ca_limit, expected_pa) =
            Self::calculate_derived_values(age, ca, pa, settings);
        Ok(Self {
            addr,
            name,
            positions,
            ca,
            pa,
            expected_ca,
            ca_limit,
            expected_pa,
            age,
        })
    }

    /// 计算预期 CA、CA 阈值与预期 PA。
    fn calculate_derived_values(
        age: f64,
        ca: u16,
        pa: u16,
        settings: &Settings,
    ) -> (u16, u16, u16) {
        (
            settings.calculate_expected_ca(age, ca),
            settings.calculate_ca_limit(age, ca, pa),
            settings.calculate_expected_pa(age, ca, pa),
        )
    }

    /// 按设置的每月增量提升 CA，但不超过 CA 阈值；增量为 0 或已达到阈值时不提升并返回 `None`。
    /// 提升后重新计算预期 CA、CA 阈值与预期 PA。
    pub(crate) fn raise_ca(&mut self, settings: &Settings) -> Option<u16> {
        let ca_gain = settings.ca_gain;
        if ca_gain == 0 || self.ca >= self.ca_limit {
            return None;
        }
        self.ca = self
            .ca
            .saturating_add(u16::from(ca_gain))
            .min(self.ca_limit);
        let (expected_ca, ca_limit, expected_pa) =
            Self::calculate_derived_values(self.age, self.ca, self.pa, settings);
        self.expected_ca = expected_ca;
        self.ca_limit = ca_limit;
        self.expected_pa = expected_pa;
        Some(self.ca)
    }
}

/// 球队位置表的一行：位置、空位数及选中的球员。
#[derive(Clone, Serialize)]
pub(crate) struct PositionTableRow {
    pub(crate) position: String,
    pub(crate) slots: usize,
    pub(crate) players: Vec<Player>,
}

/// 所控俱乐部某一时刻的状态快照：名称、可提升球员（游戏内实际 CA）、全部球员总数、
/// 球队位置表及当前游戏日期。
pub(crate) struct Snapshot {
    pub(crate) name: String,
    pub(crate) players: Vec<Player>,
    pub(crate) total_players: usize,
    pub(crate) position_table: Vec<PositionTableRow>,
    pub(crate) game_date: Date,
}

/// 按 CA 降序、PA 降序、姓名升序排序，作为界面统一展示顺序。
pub(crate) fn sort_players(players: &mut [Player]) {
    players.sort_by(|a, b| {
        b.ca.cmp(&a.ca)
            .then_with(|| b.pa.cmp(&a.pa))
            .then_with(|| a.name.cmp(&b.name))
    });
}

#[cfg(test)]
mod tests;
