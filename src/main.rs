//! FM24 工具程序入口。

mod core;
mod game;
mod tool;

// 上游源码内部使用 `crate::fields` 等路径，这里把游戏模块重导出的上游模块暴露到 crate 根。
// 这些模块来自只读上游，生成的 rustdoc 中不展示。
#[doc(hidden)]
pub(crate) use game::{
    bridge, cache, club, club_policy, fields, game_date, game_version, person, player, process,
    staff,
};

use anyhow::Result;

fn main() -> Result<()> {
    tool::run()
}
