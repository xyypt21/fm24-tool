//! 地址偏移配置结构。

use std::sync::OnceLock;

use anyhow::{Result, anyhow};
use serde::Deserialize;

/// 地址偏移配置。
#[derive(Debug, Deserialize)]
pub(crate) struct Offsets {
    pub manager_root: u64,
    pub manager_vec_begin: u64,
    pub manager_vec_end: u64,
    pub manager_shift: u64,
    pub employment: u64,
    pub team: u64,
    pub club: u64,
    pub teams_begin: u64,
    pub teams_end: u64,
    pub linked_teams_begin: u64,
    pub linked_teams_end: u64,
    pub players_begin: u64,
    pub players_end: u64,
    pub club_name: u64,
    pub player_vtable: u64,
    pub player_coach_vtable: u64,
    pub virtual_player_vtable: u64,
    pub player_coach_shift: u64,
    pub savegame_id_rva: u64,
    pub savegame_loads_off: u64,
}

impl Offsets {
    /// 获取内嵌的 `assets/offsets.toml`。配置随程序编译，不会变化，进程内只解析一次。
    pub(crate) fn load() -> Result<&'static Self> {
        static OFFSETS: OnceLock<Offsets> = OnceLock::new();
        if let Some(offsets) = OFFSETS.get() {
            return Ok(offsets);
        }
        let offsets: Offsets = toml::from_str(include_str!("../assets/offsets.toml"))
            .map_err(|e| anyhow!("解析 offsets.toml 失败：{e}"))?;
        Ok(OFFSETS.get_or_init(|| offsets))
    }
}
