//! 后台监视线程：定期读取俱乐部状态，并在游戏月份推进时提升球员 CA。
//!
//! 网页只读取这里发布的最新结果，不直接访问游戏内存。

use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use anyhow::Result;

use crate::Session;
use crate::model::Snapshot;

/// 后台轮询间隔：用于刷新页面数据，也用于及时发现月份推进。
const INTERVAL: Duration = Duration::from_secs(10);

/// 后台线程与网页共享的最新读取结果；首次读取完成前是提示信息。
pub(crate) type Shared = Arc<Mutex<Result<Snapshot, String>>>;

/// 启动后台监视线程，返回共享的读取结果。
pub(crate) fn start() -> Shared {
    let shared = Arc::new(Mutex::new(Err("正在读取…".to_string())));
    let state = Arc::clone(&shared);
    thread::spawn(move || {
        let mut monitor = Monitor::default();
        loop {
            publish(&state, monitor.refresh());
            thread::sleep(INTERVAL);
        }
    });
    shared
}

/// 监听循环持有的会话状态：附加成功后复用，读取失败则丢弃并在下轮重新附加。
#[derive(Default)]
struct Monitor {
    session: Option<Session>,
}

impl Monitor {
    /// 复用当前会话刷新状态，月份推进时提升 CA；尚无会话时先附加，任何失败都丢弃会话。
    fn refresh(&mut self) -> Result<Snapshot> {
        let active = match &mut self.session {
            Some(active) => active,
            None => self.session.insert(Session::attach()?),
        };
        let result = active.refresh();
        if result.is_err() {
            self.session = None;
        }
        result
    }
}

/// 写入一次检查的结果；读取失败时替换为错误信息，只在错误内容变化时记录日志。
fn publish(shared: &Shared, result: Result<Snapshot>) {
    let mut state = shared.lock().expect("结果锁不会中毒");
    let result = result.map_err(|error| format!("{error:#}"));
    if let Err(message) = &result {
        if state.as_ref().err() != Some(message) {
            log::warn!("读取俱乐部失败：{message}");
        }
    }
    *state = result;
}
