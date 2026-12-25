//! FM24 工具程序入口。

use log::error;

// 上游源码内部使用 `crate::fields` 等路径，这里把游戏模块重导出的上游模块暴露到 crate 根。
// 这些模块来自只读上游，生成的 rustdoc 中不展示。
#[doc(hidden)]
pub(crate) use game::{
    bridge, cache, club, club_policy, fields, game_date, game_version, person, player, process,
    staff,
};

mod game;
mod tool;

fn main() {
    std::panic::set_hook(Box::new(|info| println!("panic: {info}")));
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"))
        .target(env_logger::Target::Stdout)
        .init();
    if let Err(error) = tool::run() {
        error!("{error:#}");
        std::process::exit(1);
    }
}
