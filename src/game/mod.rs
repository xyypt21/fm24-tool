//! FM24 游戏读取与写入。
//!
//! 上游 fm-editor 源码通过 git submodule `upstream/fm-editor` 提供，
//! 这里用 `#[path]` 原样引入，不修改上游文件。

mod manager;
mod memory;
mod offsets;
mod session;
mod squad;
mod upstream;

pub(crate) use manager::Manager;
pub(crate) use session::Session;

// 上游源码内部使用 `crate::fields` 等路径，这里重导出对应模块供 crate 根再导出。
// 这些模块来自只读上游，生成的 rustdoc 中不展示。
#[doc(hidden)]
pub(crate) use upstream::{
    bridge, cache, club, club_policy, fields, game_date, game_version, person, player, process,
    staff,
};
