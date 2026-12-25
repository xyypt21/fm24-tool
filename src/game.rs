//! FM24 游戏数据模型、读取流程与上游模块引入。
//!
//! 上游 fm-editor 源码通过 git submodule `upstream/fm-editor` 提供，
//! 这里用 `#[path]` 原样引入，不修改上游文件。

use serde::Serialize;

/// 低于 18 岁时 CA 上限为 PA 的 70%。
const AGE_70: f64 = 18.0;
/// 低于 20 岁时 CA 上限为 PA 的 80%。
const AGE_80: f64 = 20.0;
/// 低于 22 岁时 CA 上限为 PA 的 90%。
const AGE_90: f64 = 22.0;
/// 22-24 岁时 CA 上限为 PA；达到 24 岁后 CA 不再增长。
const AGE_100: f64 = 24.0;

pub(crate) use lineup::{LineupDeficit, LineupPlayer};
pub(crate) use session::Session;

/// 会话读取结果：俱乐部全名、全部球员人数、候选阵容、位置差值统计及阈值、待卖球员、可提升球员。
#[derive(Debug)]
pub(crate) struct ClubData {
    pub(crate) club_name: String,
    pub(crate) player_count: usize,
    pub(crate) lineup: Vec<LineupPlayer>,
    pub(crate) deficit_threshold: u16,
    pub(crate) deficits: Vec<LineupDeficit>,
    pub(crate) sell_players: Vec<Player>,
    pub(crate) players: Vec<Player>,
}

mod growth;
mod lineup;
mod memory;
mod offsets;
mod session;
mod squad;
mod upstream;

/// 所控俱乐部球队中的一名真实球员。
#[derive(Clone, Debug, Serialize)]
pub(crate) struct Player {
    /// 球员对象在游戏进程内存中的地址，仅用于内部去重。
    #[serde(skip)]
    pub(crate) addr: u64,
    /// 是否被租借到所控俱乐部之外的球队。
    #[serde(skip)]
    pub(crate) loaned_out: bool,
    pub(crate) name: String,
    pub(crate) positions: Vec<String>,
    pub(crate) ca: u16,
    /// 按年龄计算的 CA 上限。
    pub(crate) ca_limit: u16,
    /// 按年龄和每月 CA +1 计算的预期 CA。
    pub(crate) ca_expected: u16,
    /// 按年龄和每月 CA +1 计算的预期 PA。
    pub(crate) pa_expected: u16,
    pub(crate) pa: u16,
    /// 年龄（岁），保留一位小数。
    pub(crate) age: f64,
}

impl Player {
    /// 构造球员，并按年龄计算 CA 上限：低于 18 岁为 PA 的 70%，
    /// 18-20 岁为 80%，20-22 岁为 90%，22-24 岁为 PA，
    /// 24 岁及以上为当前 CA（不再增长）；百分比向下截断。
    pub(crate) fn new(
        addr: u64,
        name: String,
        positions: Vec<String>,
        ca: u16,
        pa: u16,
        age: f64,
    ) -> Self {
        let ca_limit = if age < AGE_70 {
            (u32::from(pa) * 7 / 10) as u16
        } else if age < AGE_80 {
            (u32::from(pa) * 8 / 10) as u16
        } else if age < AGE_90 {
            (u32::from(pa) * 9 / 10) as u16
        } else if age < AGE_100 {
            pa
        } else {
            ca
        };
        let age_gap = (AGE_100 - age).max(0.0);
        let ca_expected = ((age_gap.min(1.0) * 12.0 + f64::from(ca)) as u16).min(pa);
        let pa_expected = ((age_gap.min(3.0) * 12.0 + f64::from(ca)) as u16).min(pa);
        Self {
            addr,
            loaned_out: false,
            name,
            positions,
            ca,
            ca_limit,
            ca_expected,
            pa_expected,
            pa,
            age,
        }
    }

    /// 下个月 CA 是否会按年龄上限提升。
    pub(crate) fn can_grow_ca(&self) -> bool {
        self.ca.checked_add(1).is_some_and(|ca| ca <= self.ca_limit)
    }
}

/// 按预期 CA 降序、预期 PA 降序、姓名升序排序。
pub(crate) fn sort_players(players: &mut [Player]) {
    players.sort_by(|a, b| {
        b.ca_expected
            .cmp(&a.ca_expected)
            .then_with(|| b.pa_expected.cmp(&a.pa_expected))
            .then_with(|| a.name.cmp(&b.name))
    });
}

// 上游源码内部使用 `crate::fields` 等路径，这里重导出对应模块供 crate 根再导出。
// 这些模块来自只读上游，生成的 rustdoc 中不展示。
#[doc(hidden)]
pub(crate) use upstream::{
    bridge, cache, club, club_policy, fields, game_date, game_version, person, player, process,
    staff,
};

#[cfg(test)]
mod tests;
