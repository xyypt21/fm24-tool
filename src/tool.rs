//! 可执行程序交互入口：启动后台监控与本地网页。

mod monitor;
mod web;

use anyhow::Result;

/// 启动后台每 10 秒刷新线程，并启动本地网页服务。
pub(crate) fn run() -> Result<()> {
    let state = monitor::spawn();
    web::serve(state)
}
