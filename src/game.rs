//! FM24 游戏数据模型、读取流程与上游模块引入。
//!
//! 上游 fm-editor 源码通过 git submodule `upstream/fm-editor` 提供，
//! 这里用 `#[path]` 原样引入，不修改上游文件。

mod memory;
mod offsets;
mod session;
mod squad;
mod upstream;

pub(crate) use session::Session;

use serde::Serialize;

/// 上游 schema 中的 15 个位置字段及显示缩写，顺序固定用于同熟悉度排序。
pub(crate) const POSITION_FIELDS: [(&str, &str); 15] = [
    ("pos_gk", "GK"),
    ("pos_sw", "SW"),
    ("pos_dl", "DL"),
    ("pos_dc", "DC"),
    ("pos_dr", "DR"),
    ("pos_dm", "DM"),
    ("pos_ml", "ML"),
    ("pos_mc", "MC"),
    ("pos_mr", "MR"),
    ("pos_aml", "AML"),
    ("pos_amc", "AMC"),
    ("pos_amr", "AMR"),
    ("pos_st", "ST"),
    ("pos_wbl", "WBL"),
    ("pos_wbr", "WBR"),
];

/// 所控俱乐部对象及其球队球员。
#[derive(Debug)]
pub(crate) struct Club {
    /// 俱乐部对象在游戏进程内存中的地址。
    #[allow(dead_code)]
    pub(crate) addr: u64,
    /// 俱乐部全名。
    pub(crate) name: String,
    /// 俱乐部全部球队中的真实球员，按 CA、PA 降序及姓名排序。
    pub(crate) players: Vec<Player>,
}

/// 所控俱乐部球队中的一名真实球员。
#[derive(Clone, Debug, Serialize)]
pub(crate) struct Player {
    /// 球员对象在游戏进程内存中的地址，仅用于内部去重。
    #[serde(skip)]
    pub(crate) addr: u64,
    pub(crate) name: String,
    pub(crate) positions: Vec<String>,
    pub(crate) ca: u16,
    pub(crate) pa: u16,
    pub(crate) age: u8,
}

/// 按 CA 降序、PA 降序、姓名升序排序。
pub(crate) fn sort_players(players: &mut [Player]) {
    players.sort_by(|a, b| {
        b.ca.cmp(&a.ca)
            .then_with(|| b.pa.cmp(&a.pa))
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
