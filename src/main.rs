//! FM24 当前俱乐部读取工具。
//!
//! 启动本地网页 GUI，读取正在运行的 FM24 人类主教练所控制俱乐部及其球员信息。
//! 上游 fm-editor 源码通过 git submodule `upstream/fm-editor` 提供，
//! 这里用 `#[path]` 原样引入，不修改上游文件。

mod game;
mod model;
mod monitor;
mod offsets;
mod settings;
mod upstream;
mod web;

// 上游源码内部使用 `crate::fields` 等路径，这里在 crate 根重导出对应模块。
// 这些模块来自只读上游，生成的 rustdoc 中不展示。
#[doc(hidden)]
pub use upstream::{
    bridge, cache, club, club_policy, fields, game_date, game_version, person, player, process,
    staff,
};

pub(crate) use game::Session;

use log::error;

fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    if let Err(error) = web::serve() {
        error!("{error:#}");
        std::process::exit(1);
    }
}
