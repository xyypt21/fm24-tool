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
    hide_stderr();
    std::panic::set_hook(Box::new(|info| println!("panic: {info}")));
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"))
        .target(env_logger::Target::Stdout)
        .init();
    if let Err(error) = tool::run() {
        error!("{error:#}");
        std::process::exit(1);
    }
}

/// 将标准错误重定向到空设备，屏蔽上游直接写入 stderr 的检测日志。
fn hide_stderr() {
    #[cfg(windows)]
    {
        use std::fs::OpenOptions;
        use std::os::windows::io::AsRawHandle;
        use windows::Win32::Foundation::HANDLE;
        use windows::Win32::System::Console::{STD_ERROR_HANDLE, SetStdHandle};

        let Ok(nul) = OpenOptions::new().write(true).open("NUL") else {
            return;
        };
        if unsafe { SetStdHandle(STD_ERROR_HANDLE, HANDLE(nul.as_raw_handle())) }.is_ok() {
            // 句柄需保持有效到进程结束。
            std::mem::forget(nul);
        }
    }
}
