//! 后台监控：每 10 秒读取一次所控俱乐部信息并更新共享快照。

use std::sync::Arc;
use std::thread;
use std::time::Duration;

use anyhow::Result;
use arc_swap::ArcSwap;
use serde::Serialize;

use crate::game::{ClubData, LineupDeficit, LineupPlayer, Player, Session};

/// 刷新间隔。
const REFRESH_INTERVAL: Duration = Duration::from_secs(10);

/// 最近一次读取状态。
#[derive(Default, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub(crate) enum SnapshotState {
    /// 尚未完成首次读取。
    #[default]
    Loading,
    /// 读取成功，包含所控俱乐部全名、全部球员人数、候选阵容、差值统计及阈值、待卖球员与仍可提升 CA 的球员。
    Ready {
        club_name: String,
        player_count: usize,
        lineup: Vec<LineupPlayer>,
        deficit_threshold: u16,
        deficits: Vec<LineupDeficit>,
        sell_players: Vec<Player>,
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
                Ok(data) => SnapshotState::Ready {
                    club_name: data.club_name,
                    player_count: data.player_count,
                    lineup: data.lineup,
                    deficit_threshold: data.deficit_threshold,
                    deficits: data.deficits,
                    sell_players: data.sell_players,
                    players: data.players,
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

/// 通过会话读取最新状态；未附加或读取失败时清空会话，下次刷新重新附加。
fn read_with_session(session: &mut Option<Session>) -> Result<ClubData> {
    if session.is_none() {
        *session = Some(Session::attach()?);
    }
    let result = session.as_mut().expect("会话已附加").read_club();
    if result.is_err() {
        *session = None;
    }
    result
}
