//! 后台监视线程：定期读取俱乐部状态，并在游戏月份推进时提升球员 CA。
//!
//! 网页只读取这里发布的最新结果，不直接访问游戏内存。

use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use anyhow::Result;

use crate::Session;
use crate::model::ClubState;

/// 后台轮询间隔：用于刷新页面数据，也用于及时发现月份推进。
const INTERVAL: Duration = Duration::from_secs(10);

/// 后台线程与网页共享的最新读取结果；首次读取完成前是提示信息。
pub(crate) type Shared = Arc<Mutex<Result<ClubState, String>>>;

/// 启动后台监视线程，返回共享的读取结果。
pub(crate) fn start() -> Shared {
    let shared = Arc::new(Mutex::new(Err("正在读取…".to_string())));
    let state = Arc::clone(&shared);
    thread::spawn(move || run(state));
    shared
}

/// 后台循环：读取状态并发布，然后等待下一轮。
fn run(shared: Shared) {
    let mut session = None;
    loop {
        publish(&shared, step(&mut session));
        thread::sleep(INTERVAL);
    }
}

/// 执行一次检查：复用会话读取状态，月份推进时提升 CA；任何失败都丢弃会话，
/// 下轮重新附加。
fn step(session: &mut Option<Session>) -> Result<ClubState> {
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
fn publish(shared: &Shared, result: Result<ClubState>) {
    let mut state = shared.lock().expect("结果锁不会中毒");
    match result {
        Ok(club) => *state = Ok(club),
        Err(error) => {
            let message = format!("{error:#}");
            if state.as_ref().err() != Some(&message) {
                log::warn!("读取俱乐部失败：{message}");
            }
            *state = Err(message);
        }
    }
}
