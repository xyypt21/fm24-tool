//! 后台监控：每 10 秒读取一次所控俱乐部信息并更新共享快照。

use std::sync::Arc;
use std::thread;
use std::time::Duration;

use anyhow::Result;
use arc_swap::ArcSwap;
use serde::Serialize;

use crate::game::{LineupColumn, Player, Session, build_lineup};

/// 刷新间隔。
const REFRESH_INTERVAL: Duration = Duration::from_secs(10);

/// 最近一次读取状态。
#[derive(Default, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub(crate) enum SnapshotState {
    /// 尚未完成首次读取。
    #[default]
    Loading,
    /// 读取成功，包含所控俱乐部全名、候选阵容与仍可提升 CA 的球员。
    Ready {
        club_name: String,
        lineup: Vec<LineupColumn>,
        players: Vec<Player>,
    },
    /// 读取失败，包含最近一次错误信息。
    Failed { error: String },
}

/// 启动后台刷新线程，首次附加 FM24 后复用同一进程，每 10 秒刷新快照。
pub(crate) fn spawn() -> Arc<ArcSwap<SnapshotState>> {
    let state = Arc::new(ArcSwap::from_pointee(SnapshotState::default()));
    let shared = Arc::clone(&state);
    thread::spawn(move || {
        let mut session = None;
        loop {
            let snapshot = match read_with_session(&mut session) {
                Ok((club_name, players)) => {
                    let lineup = build_lineup(&players);
                    SnapshotState::Ready {
                        club_name,
                        lineup,
                        players,
                    }
                }
                Err(error) => SnapshotState::Failed {
                    error: format!("{error:#}"),
                },
            };
            shared.store(Arc::new(snapshot));
            thread::sleep(REFRESH_INTERVAL);
        }
    });
    state
}

/// 通过会话读取最新状态；未附加或读取失败时清空会话，下次刷新重新附加。
fn read_with_session(session: &mut Option<Session>) -> Result<(String, Vec<Player>)> {
    if session.is_none() {
        *session = Some(Session::attach()?);
    }
    let result = session.as_mut().expect("会话已附加").read_club();
    if result.is_err() {
        *session = None;
    }
    result
}
