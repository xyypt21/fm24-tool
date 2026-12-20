//! 读取结果的数据结构。

use anyhow::{Result, bail};
use serde::Serialize;
use time::Date;

/// 球员 CA 成长规则：年龄上限、三档阈值年龄与每月增量。
#[derive(Clone, Copy)]
pub(crate) struct GrowthRules {
    pub(crate) max_age: u8,
    pub(crate) age_young: u8,
    pub(crate) age_mid: u8,
    pub(crate) age_old: u8,
    pub(crate) ca_gain: u8,
}

impl Default for GrowthRules {
    fn default() -> Self {
        Self {
            max_age: 24,
            age_young: 18,
            age_mid: 20,
            age_old: 22,
            ca_gain: 1,
        }
    }
}

/// 球员姓名与能力值。
#[derive(Clone, Serialize)]
pub(crate) struct Player {
    /// 仅用于内部去重，不输出到接口。
    #[serde(skip)]
    pub(crate) addr: u64,
    pub(crate) name: String,
    pub(crate) positions: String,
    ca: u16,
    pa: u16,
    /// 按剩余成长年数（最多 1 年）估算的预期 CA。
    pub(crate) expected_ca: u16,
    /// 当前年龄对应的 CA 阈值，CA 提升不超过该值。
    pub(crate) ca_limit: u16,
    /// 按剩余成长年数（最多 3 年）估算的预期 PA，不超过 PA。
    pub(crate) expected_pa: u16,
    /// 球员年龄（保留一位小数），只读展示。
    pub(crate) age: f64,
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
        rules: &GrowthRules,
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
            Self::calculate_derived_values(age, ca, pa, rules);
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

    /// 获取球员当前 CA。
    pub(crate) fn get_ca(&self) -> u16 {
        self.ca
    }

    /// 获取球员当前 PA。
    pub(crate) fn get_pa(&self) -> u16 {
        self.pa
    }

    /// 计算预期 CA、CA 阈值与预期 PA。
    ///
    /// - 预期 CA：达到或超过年龄上限时为当前 CA；否则为当前 CA 加上
    ///   `min(年龄上限 - 年龄, 1) * 12 * 每月增量`，向下取整。
    /// - CA 阈值：低于三档分界年龄时分别为 PA 的 70%/80%/90%（向下截断），
    ///   低于年龄上限时为 PA 的 100%，达到年龄上限时为当前 CA。
    /// - 预期 PA：达到或超过年龄上限时为当前 CA；否则为当前 CA 加上
    ///   `min(年龄上限 - 年龄, 3) * 12 * 每月增量`，向下取整且不超过 PA。
    fn calculate_derived_values(
        age: f64,
        ca: u16,
        pa: u16,
        rules: &GrowthRules,
    ) -> (u16, u16, u16) {
        let ca_gain = f64::from(rules.ca_gain);
        let age_span = f64::from(rules.max_age) - age;
        let expected_ca =
            (f64::from(ca) + age_span.clamp(0.0, 1.0) * 12.0 * ca_gain).floor() as u16;
        let expected_pa = (f64::from(ca) + age_span.clamp(0.0, 3.0) * 12.0 * ca_gain)
            .floor()
            .min(f64::from(pa)) as u16;
        let ca_limit = if age < f64::from(rules.age_young) {
            u32::from(pa) * 70 / 100
        } else if age < f64::from(rules.age_mid) {
            u32::from(pa) * 80 / 100
        } else if age < f64::from(rules.age_old) {
            u32::from(pa) * 90 / 100
        } else if age < f64::from(rules.max_age) {
            u32::from(pa)
        } else {
            u32::from(ca)
        } as u16;
        (expected_ca, ca_limit, expected_pa)
    }

    /// 预览 CA 提升：增量为 0 或增加 `ca_gain` 后超过 CA 阈值时不能提升并返回 `None`，
    /// 否则返回提升后的 CA，不修改球员。
    pub(crate) fn preview(&self, ca_gain: u8) -> Option<u16> {
        let expected = self.get_ca().saturating_add(u16::from(ca_gain));
        (ca_gain > 0 && expected <= self.ca_limit).then_some(expected)
    }

    /// 按预览结果提升 CA；不能提升时返回 `None`，否则更新 CA 并重算预期 CA、CA 阈值与预期 PA。
    pub(crate) fn write(&mut self, rules: &GrowthRules) -> Option<u16> {
        let ca = self.preview(rules.ca_gain)?;
        self.ca = ca;
        let (expected_ca, ca_limit, expected_pa) =
            Self::calculate_derived_values(self.age, ca, self.get_pa(), rules);
        self.expected_ca = expected_ca;
        self.ca_limit = ca_limit;
        self.expected_pa = expected_pa;
        Some(ca)
    }
}

/// 网页表格：名称、表头与数据行。
#[derive(Clone, Serialize)]
pub(crate) struct Table<Row> {
    pub(crate) name: String,
    pub(crate) headers: Vec<String>,
    pub(crate) rows: Vec<Row>,
}

impl<Row> Table<Row> {
    /// 用表格名称、表头与数据行构造表格。
    pub(crate) fn new(name: &str, headers: &[&str], rows: Vec<Row>) -> Self {
        Self {
            name: name.to_string(),
            headers: headers.iter().map(|header| header.to_string()).collect(),
            rows,
        }
    }
}

/// 可提升球员表的名称与表头。
pub(crate) const PLAYER_TABLE_NAME: &str = "可提升球员";
pub(crate) const PLAYER_TABLE_HEADERS: [&str; 8] = [
    "姓名", "位置", "年龄", "CA", "预期CA", "阈值", "PA", "预期PA",
];

/// 位置表的名称与表头。
pub(crate) const POSITION_TABLE_NAME: &str = "位置表";
pub(crate) const POSITION_TABLE_HEADERS: [&str; 6] =
    ["位置", "第几位", "球员名字", "年龄", "预期CA", "预期PA"];

/// 球队位置表中的一名球员：位置、空位数、姓名、年龄与预期能力值。
#[derive(Clone, Serialize)]
pub(crate) struct PositionTableRow {
    pub(crate) position: String,
    pub(crate) slots: usize,
    pub(crate) name: String,
    pub(crate) age: f64,
    pub(crate) expected_ca: u16,
    pub(crate) expected_pa: u16,
}

/// 所控俱乐部某一时刻的状态快照：名称、可提升球员表（游戏内实际 CA）、全部球员总数、
/// 球队位置表及当前游戏日期。
pub(crate) struct Snapshot {
    pub(crate) name: String,
    pub(crate) player_table: Table<Player>,
    pub(crate) total_players: usize,
    pub(crate) position_table: Table<PositionTableRow>,
    pub(crate) game_date: Date,
}

/// 按 CA 降序、PA 降序、姓名升序排序，作为界面统一展示顺序。
pub(crate) fn sort_players(players: &mut [Player]) {
    players.sort_by(|a, b| {
        b.get_ca()
            .cmp(&a.get_ca())
            .then_with(|| b.get_pa().cmp(&a.get_pa()))
            .then_with(|| a.name.cmp(&b.name))
    });
}

#[cfg(test)]
mod tests;
