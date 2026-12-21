//! FM24 当前俱乐部读取工具。
//!
//! 启动本地网页 GUI，读取正在运行的 FM24 人类主教练所控制俱乐部及其球员信息。

mod monitor;
mod web;

use log::error;

fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    fm24_core::current_settings();

    if let Err(error) = web::serve() {
        error!("{error:#}");
        std::process::exit(1);
    }
}
