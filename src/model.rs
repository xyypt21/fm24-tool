//! 读取结果的数据结构。

use anyhow::{Result, bail};
use serde::Serialize;
use time::Date;

/// 球员姓名与能力值。
#[derive(Serialize)]
pub(crate) struct Player {
    /// 仅用于内部去重，不输出到接口。
    #[serde(skip)]
    pub(crate) addr: u64,
    /// 人员信息块偏移（普通球员 0，球员兼职员 `0xF0`），保留给后续字段读取。
    #[serde(skip)]
    #[allow(dead_code)]
    pub(crate) person_shift: u64,
    pub(crate) name: String,
    ca: u16,
    pa: u16,
    age: f64,
}

impl Player {
    /// 构造球员，要求 CA、PA 在 1-200 之间且 CA 不大于 PA，年龄在 10-60 岁之间。
    pub(crate) fn new(
        addr: u64,
        person_shift: u64,
        name: String,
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
        Ok(Self {
            addr,
            person_shift,
            name,
            ca,
            pa,
            age,
        })
    }

    /// 按 `ca_gain` 提升 CA，但不超过 PA；年龄达到上限（含）、增量为 0 或已满 PA 时
    /// 不提升并返回 `None`。
    pub(crate) fn raise_ca(&mut self, max_age: u8, ca_gain: u8) -> Option<u16> {
        if ca_gain == 0 || self.age >= f64::from(max_age) || self.ca >= self.pa {
            return None;
        }
        self.ca = self.ca.saturating_add(u16::from(ca_gain)).min(self.pa);
        Some(self.ca)
    }
}

/// 所控俱乐部某一时刻的状态快照：名称、全部球员及当前游戏日期。
pub(crate) struct Snapshot {
    pub(crate) name: String,
    pub(crate) players: Vec<Player>,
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
