//! 后台监视线程：定期读取俱乐部状态，并在游戏月份推进时提升球员 CA。
//!
//! 网页通过长轮询等待这里发布的最新结果，不直接访问游戏内存。

use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::Duration;

use anyhow::Result;

use crate::Session;
use crate::model::Snapshot;

/// 后台轮询间隔：用于刷新页面数据，也用于及时发现月份推进。
const INTERVAL: Duration = Duration::from_secs(10);

/// 后台线程与网页共享的最新结果及更新版本号。
pub(crate) struct Shared {
    state: Mutex<State>,
    changed: Condvar,
}

struct State {
    version: u64,
    result: Arc<Result<Snapshot, String>>,
}

impl Shared {
    fn new() -> Self {
        Self {
            state: Mutex::new(State {
                version: 0,
                result: Arc::new(Err("正在读取…".to_string())),
            }),
            changed: Condvar::new(),
        }
    }

    /// 返回当前版本号和最新结果。
    pub(crate) fn current(&self) -> (u64, Arc<Result<Snapshot, String>>) {
        let state = self.state.lock().expect("结果锁不会中毒");
        (state.version, Arc::clone(&state.result))
    }

    /// 等待版本号大于 `seen`；超时返回 `None`。
    pub(crate) fn wait_after(
        &self,
        seen: u64,
        timeout: Duration,
    ) -> Option<(u64, Arc<Result<Snapshot, String>>)> {
        let state = self.state.lock().expect("结果锁不会中毒");
        let (state, _) = self
            .changed
            .wait_timeout_while(state, timeout, |state| state.version <= seen)
            .expect("结果锁不会中毒");
        if state.version <= seen {
            return None;
        }
        Some((state.version, Arc::clone(&state.result)))
    }
}

/// 启动后台监视线程，返回共享结果。
pub(crate) fn start() -> Arc<Shared> {
    let shared = Arc::new(Shared::new());
    let state = Arc::clone(&shared);
    thread::spawn(move || run(state));
    shared
}

/// 后台循环：读取状态并发布，然后等待下一轮。
fn run(shared: Arc<Shared>) {
    let mut session = None;
    loop {
        publish(&shared, step(&mut session));
        thread::sleep(INTERVAL);
    }
}

/// 执行一次检查：复用会话读取状态，月份推进时提升 CA；任何失败都丢弃会话，
/// 下轮重新附加。
fn step(session: &mut Option<Session>) -> Result<Snapshot> {
    if session.is_none() {
        *session = Some(Session::attach()?);
    }
    let result = session
        .as_mut()
        .expect("会话已在上面初始化")
        .advance_month();
    if result.is_err() {
        *session = None;
    }
    result
}

/// 写入一次检查的结果；读取失败时替换为错误信息，只在错误内容变化时记录日志。
fn publish(shared: &Shared, result: Result<Snapshot>) {
    let mut state = shared.state.lock().expect("结果锁不会中毒");
    let result = match result {
        Ok(snapshot) => Ok(snapshot),
        Err(error) => {
            let message = format!("{error:#}");
            let previous = match &*state.result {
                Ok(_) => None,
                Err(previous) => Some(previous.as_str()),
            };
            if previous != Some(message.as_str()) {
                log::warn!("读取俱乐部失败：{message}");
            }
            Err(message)
        }
    };
    state.result = Arc::new(result);
    state.version += 1;
    drop(state);
    shared.changed.notify_all();
}
