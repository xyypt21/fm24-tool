//! 后台监控：每 10 秒读取一次所控俱乐部信息并更新共享快照。

use std::sync::Arc;
use std::thread;
use std::time::Duration;

use arc_swap::ArcSwap;
use serde::Serialize;

use crate::game::Manager;

/// 刷新间隔。
const REFRESH_INTERVAL: Duration = Duration::from_secs(10);

/// 最近一次读取结果。
#[derive(Clone, Default, Serialize)]
pub(crate) struct Snapshot {
    /// 所控俱乐部全名；读取成功时有值。
    pub(crate) club_name: Option<String>,
    /// 最近一次读取失败信息；读取成功时为空。
    pub(crate) error: Option<String>,
}

impl Snapshot {
    /// 编码为前端接口使用的 JSON。
    pub(crate) fn to_json(&self) -> String {
        serde_json::to_string(self).expect("快照 JSON 序列化失败")
    }
}

/// 启动后台刷新线程，立即读取一次，之后每 10 秒刷新快照。
pub(crate) fn spawn() -> Arc<ArcSwap<Snapshot>> {
    let state = Arc::new(ArcSwap::from_pointee(Snapshot::default()));
    let shared = Arc::clone(&state);
    thread::spawn(move || {
        loop {
            let snapshot = match Manager::read() {
                Ok(manager) => Snapshot {
                    club_name: Some(manager.club_name),
                    error: None,
                },
                Err(error) => Snapshot {
                    club_name: None,
                    error: Some(format!("{error:#}")),
                },
            };
            shared.store(Arc::new(snapshot));
            thread::sleep(REFRESH_INTERVAL);
        }
    });
    state
}
