//! 后台监控：每 10 秒读取一次所控俱乐部信息并更新共享快照。

use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use crate::game::Manager;

/// 刷新间隔。
const REFRESH_INTERVAL: Duration = Duration::from_secs(10);

/// 最近一次读取结果。
#[derive(Clone, Default)]
pub(crate) struct Snapshot {
    /// 所控俱乐部全名；读取成功时有值。
    pub(crate) club_name: Option<String>,
    /// 最近一次读取失败信息；读取成功时为空。
    pub(crate) error: Option<String>,
}

impl Snapshot {
    /// 编码为前端接口使用的 JSON。
    pub(crate) fn to_json(&self) -> String {
        serde_json::json!({
            "club_name": self.club_name.as_deref(),
            "error": self.error.as_deref(),
        })
        .to_string()
    }
}

/// 启动后台刷新线程，立即读取一次，之后每 10 秒刷新快照。
pub(crate) fn spawn() -> Arc<Mutex<Snapshot>> {
    let state = Arc::new(Mutex::new(Snapshot::default()));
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
            if let Ok(mut current) = shared.lock() {
                *current = snapshot;
            }
            thread::sleep(REFRESH_INTERVAL);
        }
    });
    state
}
