//! 后台监视线程：定期读取俱乐部状态，并在游戏月份推进时提升球员 CA。
//!
//! 网页只读取这里发布的快照，不直接访问游戏内存。

use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use anyhow::Result;
use time::Date;

use crate::Session;
use crate::model::Player;

/// 后台轮询间隔：用于刷新页面数据，也用于及时发现月份推进。
const INTERVAL: Duration = Duration::from_secs(10);

/// 后台线程发布的最新状态；读取失败时保留上一次成功的数据。
#[derive(Default)]
pub(crate) struct Snapshot {
    pub(crate) club: String,
    pub(crate) players: Vec<Player>,
    pub(crate) game_date: Option<Date>,
    pub(crate) error: Option<String>,
}

/// 后台线程与网页共享的快照。
pub(crate) type Shared = Arc<Mutex<Snapshot>>;

/// 启动后台监视线程，返回共享快照。
pub(crate) fn start() -> Shared {
    let shared = Shared::default();
    let snapshot = Arc::clone(&shared);
    thread::spawn(move || run(snapshot));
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

/// 执行一次检查：复用会话读取状态，月份推进时提升 CA；游戏退出后丢弃会话。
fn step(session: &mut Option<Session>) -> Result<(String, Vec<Player>, Date)> {
    if session.is_none() {
        *session = Some(Session::attach()?);
    }
    let result = session
        .as_mut()
        .expect("会话已在上面初始化")
        .advance_month();
    if result.is_err() && session.as_ref().is_some_and(|session| !session.is_alive()) {
        *session = None;
    }
    result
}

/// 写入一次检查的结果；失败时保留旧数据，只在错误内容变化时记录日志。
fn publish(shared: &Shared, result: Result<(String, Vec<Player>, Date)>) {
    let mut snapshot = shared.lock().expect("快照锁不会中毒");
    match result {
        Ok((club, players, game_date)) => {
            snapshot.club = club;
            snapshot.players = players;
            snapshot.game_date = Some(game_date);
            snapshot.error = None;
        }
        Err(error) => {
            let message = format!("{error:#}");
            if snapshot.error.as_deref() != Some(message.as_str()) {
                log::warn!("读取俱乐部失败：{message}");
            }
            snapshot.error = Some(message);
        }
    }
}
