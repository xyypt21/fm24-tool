//! 读取结果的数据结构。

use std::cell::RefCell;
use std::collections::BTreeMap;

use anyhow::{Result, bail};
use serde::Serialize;
use time::Date;

pub(crate) use crate::settings::{Settings, read_settings, write_settings};

thread_local! {
    /// 当前线程使用的设置，由 `RuntimeSettings::load` 每轮刷新，`Player::new` 构造时读取。
    static CURRENT_SETTINGS: RefCell<Settings> = RefCell::new(Settings::default());
}

/// 用当前线程的设置执行操作。
fn with_current_settings<R>(f: impl FnOnce(&Settings) -> R) -> R {
    CURRENT_SETTINGS.with(|settings| f(&settings.borrow()))
}

/// 替换当前线程的设置。
fn replace_current_settings(settings: Settings) {
    CURRENT_SETTINGS.with(|current| *current.borrow_mut() = settings);
}

/// 球员姓名、能力值与成长派生值。
#[derive(Clone, Serialize)]
pub(crate) struct Player {
    /// 仅用于内部去重，不输出到接口。
    #[serde(skip)]
    pub(crate) addr: u64,
    pub(crate) name: String,
    pub(crate) positions: Vec<String>,
    pub(crate) ca: u16,
    pub(crate) pa: u16,
    /// 按剩余成长年数（最多 1 年）估算的预期 CA。
    pub(crate) expected_ca: u16,
    /// 当前年龄对应的 CA 阈值，CA 提升不超过该值。
    pub(crate) limit_ca: u16,
    /// 按剩余成长年数（最多 3 年）估算的预期 PA，不超过 PA。
    pub(crate) expected_pa: u16,
    /// 下月提升后的 CA；`None` 表示按当前设置不能提升。
    #[serde(skip)]
    pub(crate) new_ca: Option<u16>,
    /// 球员年龄（保留一位小数），只读展示。
    pub(crate) age: f64,
}

impl Player {
    /// 构造球员，要求 CA、PA 在 1-200 之间且 CA 不大于 PA，年龄在 10-60 岁之间；
    /// 同时按当前设置计算预期 CA、limit_ca、预期 PA 与下月提升后的 new_ca。
    pub(crate) fn new(
        addr: u64,
        name: String,
        positions: Vec<String>,
        ca: u16,
        pa: u16,
        age: f64,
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
        let (expected_ca, limit_ca, expected_pa, new_ca) = with_current_settings(|settings| {
            let (expected_ca, limit_ca, expected_pa) =
                calculate_derived_values(age, ca, pa, settings);
            let new_ca = Self::calculate_new_ca(ca, limit_ca, u16::from(settings.ca_gain));
            (expected_ca, limit_ca, expected_pa, new_ca)
        });
        Ok(Self {
            addr,
            name,
            positions,
            ca,
            pa,
            expected_ca,
            limit_ca,
            expected_pa,
            new_ca,
            age,
        })
    }

    /// 计算一次 CA 提升后的 CA；增量为 0 或提升后超过阈值时返回 `None`。
    fn calculate_new_ca(ca: u16, limit_ca: u16, ca_gain: u16) -> Option<u16> {
        let new_ca = ca.saturating_add(ca_gain);
        (ca_gain > 0 && new_ca <= limit_ca).then_some(new_ca)
    }

    /// 应用 `new_ca` 提升一次 CA，返回提升后的 CA；不能提升时返回 `None`。
    ///
    /// 提升后按本次增量同步预期 CA、预期 PA，并计算下一次可提升的 CA。
    pub(crate) fn write(&mut self) -> Option<u16> {
        let new_ca = self.new_ca?;
        let gain = new_ca - self.ca;
        self.ca = new_ca;
        self.expected_ca += gain;
        self.expected_pa = self.expected_pa.saturating_add(gain).min(self.pa);
        self.new_ca = Self::calculate_new_ca(self.ca, self.limit_ca, gain);
        Some(new_ca)
    }
}

/// 计算预期 CA、CA 阈值与预期 PA。
///
/// - 预期 CA：达到或超过年龄上限时为当前 CA；否则为当前 CA 加上
///   `min(年龄上限 - 年龄, 1) * 12 * 每月增量`，向下取整。
/// - CA 阈值：低于三档分界年龄时分别为 PA 的 70%/80%/90%（向下截断），
///   低于年龄上限时为 PA 的 100%，达到年龄上限时为当前 CA。
/// - 预期 PA：达到或超过年龄上限时为当前 CA；否则为当前 CA 加上
///   `min(年龄上限 - 年龄, 3) * 12 * 每月增量`，向下取整且不超过 PA。
fn calculate_derived_values(age: f64, ca: u16, pa: u16, settings: &Settings) -> (u16, u16, u16) {
    let ca_gain = f64::from(settings.ca_gain);
    let age_span = f64::from(settings.max_age) - age;
    let expected_ca = (f64::from(ca) + age_span.clamp(0.0, 1.0) * 12.0 * ca_gain).floor() as u16;
    let expected_pa = (f64::from(ca) + age_span.clamp(0.0, 3.0) * 12.0 * ca_gain)
        .floor()
        .min(f64::from(pa)) as u16;
    let limit_ca = if age < f64::from(settings.age_young) {
        u32::from(pa) * 70 / 100
    } else if age < f64::from(settings.age_mid) {
        u32::from(pa) * 80 / 100
    } else if age < f64::from(settings.age_old) {
        u32::from(pa) * 90 / 100
    } else if age < f64::from(settings.max_age) {
        u32::from(pa)
    } else {
        u32::from(ca)
    } as u16;
    (expected_ca, limit_ca, expected_pa)
}

/// 一轮刷新使用的设置快照：读取设置并提供位置人数与增量，同时更新当前线程供 `Player::new` 使用。
pub(crate) struct RuntimeSettings {
    settings: Settings,
}

impl RuntimeSettings {
    /// 从设置文件读取当前设置，并更新当前线程供 `Player::new` 使用。
    pub(crate) fn load() -> Self {
        let settings = read_settings();
        replace_current_settings(settings.clone());
        Self { settings }
    }

    /// 获取球队位置人数设置。
    pub(crate) fn get_team_positions(&self) -> &BTreeMap<String, u8> {
        &self.settings.team_positions
    }

    /// 获取每月 CA 提升量。
    pub(crate) fn get_ca_gain(&self) -> u8 {
        self.settings.ca_gain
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
        b.ca.cmp(&a.ca)
            .then_with(|| b.pa.cmp(&a.pa))
            .then_with(|| a.name.cmp(&b.name))
    });
}

#[cfg(test)]
mod tests;
