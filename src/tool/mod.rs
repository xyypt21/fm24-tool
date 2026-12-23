//! 可执行程序交互入口，后续加入后台监控与本地网页。

use anyhow::Result;

/// 运行命令行工具，当前输出所控俱乐部全名。
pub(crate) fn run() -> Result<()> {
    let manager = crate::game::Manager::read()?;
    println!("{}", manager.club_name);
    Ok(())
}
