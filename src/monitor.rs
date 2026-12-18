//! 后台监视线程：定期读取俱乐部状态，并在游戏月份推进时提升球员 CA。
//!
//! 网页只读取这里发布的最新结果，不直接访问游戏内存。

use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use anyhow::Result;

use crate::Session;
use crate::model::Snapshot;
use crate::settings;

/// 后台轮询间隔：用于刷新页面数据，也用于及时发现月份推进。
const INTERVAL: Duration = Duration::from_secs(10);

/// 后台线程与网页共享的最新读取结果；首次读取完成前是提示信息。
pub(crate) type Shared = Arc<Mutex<Result<Snapshot, String>>>;

/// 启动后台监视线程，返回共享的读取结果。
pub(crate) fn start() -> Shared {
    let shared = Arc::new(Mutex::new(Err("正在读取…".to_string())));
    let worker = Arc::clone(&shared);
    thread::spawn(move || {
        let mut session = None;
        loop {
            let settings = settings::read_settings();
            publish(
                &worker,
                refresh_session(&mut session, settings.max_age, settings.ca_gain),
            );
            thread::sleep(INTERVAL);
        }
    });
    shared
}

/// 复用当前会话刷新状态，月份推进时提升 CA；尚无会话时先附加，失败则丢弃会话。
fn refresh_session(session: &mut Option<Session>, max_age: u8, ca_gain: u8) -> Result<Snapshot> {
    if session.is_none() {
        *session = Some(Session::attach()?);
    }
    let result = session
        .as_mut()
        .expect("会话已在上面初始化")
        .refresh(max_age, ca_gain);
    if result.is_err() {
        *session = None;
    }
    result
}

/// 写入一次检查的结果；读取失败时替换为错误信息，只在错误内容变化时记录日志。
fn publish(shared: &Shared, result: Result<Snapshot>) {
    let result = result.map_err(|error| format!("{error:#}"));
    let mut latest = shared.lock().expect("结果锁不会中毒");
    if let Err(message) = &result {
        if latest.as_ref().err() != Some(message) {
            log::warn!("读取俱乐部失败：{message}");
        }
    }
    *latest = result;
}
