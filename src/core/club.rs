//! 所控俱乐部模型。

use super::Player;

/// 所控俱乐部对象及其球队球员。
#[derive(Debug)]
pub(crate) struct Club {
    /// 俱乐部对象在游戏进程内存中的地址。
    #[allow(dead_code)]
    pub(crate) addr: u64,
    /// 俱乐部全名。
    pub(crate) name: String,
    /// 俱乐部全部球队中的真实球员，按 CA、PA 降序及姓名排序。
    pub(crate) players: Vec<Player>,
}
