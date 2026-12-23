//! 后台监控：每 10 秒读取一次所控俱乐部信息并更新共享快照。

use std::sync::Arc;
use std::thread;
use std::time::Duration;

use arc_swap::ArcSwap;
use serde::Serialize;

use crate::core::Player;
use crate::game::Manager;

/// 刷新间隔。
const REFRESH_INTERVAL: Duration = Duration::from_secs(10);

/// 最近一次读取状态。
#[derive(Default, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub(crate) enum SnapshotState {
    /// 尚未完成首次读取。
    #[default]
    Loading,
    /// 读取成功，包含所控俱乐部全名与全部球员。
    Ready {
        club_name: String,
        players: Vec<Player>,
    },
    /// 读取失败，包含最近一次错误信息。
    Failed { error: String },
}

/// 启动后台刷新线程，立即读取一次，之后每 10 秒刷新快照。
pub(crate) fn spawn() -> Arc<ArcSwap<SnapshotState>> {
    let state = Arc::new(ArcSwap::from_pointee(SnapshotState::default()));
    let shared = Arc::clone(&state);
    thread::spawn(move || {
        loop {
            let snapshot = match Manager::read() {
                Ok(manager) => SnapshotState::Ready {
                    club_name: manager.club.name,
                    players: manager.club.players,
                },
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
