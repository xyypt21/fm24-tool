//! 后台监控：每 10 秒读取一次所控俱乐部信息并更新共享快照。

use std::sync::Arc;
use std::thread;
use std::time::Duration;

use anyhow::Result;
use arc_swap::ArcSwap;
use log::info;
use serde::Serialize;

use crate::game::{Club, Player, Session};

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

/// 启动后台刷新线程，首次附加 FM24 后复用同一进程，每 10 秒刷新快照。
pub(crate) fn spawn() -> Arc<ArcSwap<SnapshotState>> {
    let state = Arc::new(ArcSwap::from_pointee(SnapshotState::default()));
    let shared = Arc::clone(&state);
    thread::spawn(move || {
        let mut session = None;
        let mut last_save = None;
        loop {
            let snapshot = match read_with_session(&mut session, &mut last_save) {
                Ok(club) => SnapshotState::Ready {
                    club_name: club.name,
                    players: club.players,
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
/// 读档次数保存在会话之外，重新附加后仍能发现读档变化。
fn read_with_session(session: &mut Option<Session>, last_save: &mut Option<u64>) -> Result<Club> {
    if session.is_none() {
        *session = Some(Session::attach()?);
    }
    let result = read_club_and_check_save(session.as_ref().expect("会话已附加"), last_save);
    if result.is_err() {
        *session = None;
    }
    result
}

/// 读取俱乐部并比较读档次数；首次读取只记录基准，变化时输出日志。
fn read_club_and_check_save(session: &Session, last_save: &mut Option<u64>) -> Result<Club> {
    let club = session.read_club()?;
    let save = session.save_mark()?;
    if let Some((previous, current)) = observe_save(last_save, save) {
        info!("检测到读档：读档次数 {previous} -> {current}");
    }
    Ok(club)
}

/// 更新读档次数基准；首次记录或次数未变返回 `None`，变化时返回前后值。
fn observe_save(last_save: &mut Option<u64>, save: u64) -> Option<(u64, u64)> {
    let previous = last_save.replace(save);
    match previous {
        Some(previous) if previous != save => Some((previous, save)),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
