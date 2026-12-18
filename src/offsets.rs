//! FM24 内存偏移常量（FM24 24.4.2+2081827，Epic schema FM24_EPIC）。
//!
//! 上游 schema 已定义的偏移（人类主教练位移、employment/team/club 子记录、
//! 俱乐部全名字段、球员 CA/PA/生日字段）直接从 `fm.schemas()` 获取，这里只保留
//! 上游未覆盖或与实机不一致的偏移。
//!
//! 来源：fm_offsets_info.json 的 human_manager_chain，以及实机内存确认。

use anyhow::{Result, anyhow};

use crate::process::FmProcess;

/// 从上游 schema 读取字段偏移；字段未映射时报错。
pub(crate) fn schema_offset(fm: &FmProcess, field: &str) -> Result<usize> {
    fm.schemas()
        .offset_of(field)
        .ok_or_else(|| anyhow!("{field} 未映射"))
}

// ---------------------------------------------------------------------------
// 人类主教练容器：fm.exe + root -> 容器 -> 主教练指针数组 -> 主教练对象
// ---------------------------------------------------------------------------

/// fm.exe 模块相对偏移：指向人类主教练容器对象。
pub(crate) const MANAGER_ROOT: u64 = 0x6365118;
/// 容器对象内主教练指针数组起止偏移（数组只有 1 个元素：人类主教练对象）。
pub(crate) const MANAGER_VEC_BEGIN: u64 = 0x18;
pub(crate) const MANAGER_VEC_END: u64 = 0x20;

// ---------------------------------------------------------------------------
// 俱乐部：球队列表
// ---------------------------------------------------------------------------

/// 俱乐部对象内自有球队指针数组起止偏移（一线队、青年队等）。
///
/// 起始偏移与上游 `club_sub_records` 的 `teams` 一致，但上游未提供区间结束偏移。
pub(crate) const TEAMS_BEGIN: u64 = 0x18;
pub(crate) const TEAMS_END: u64 = 0x20;
/// 俱乐部对象内关联球队指针数组起止偏移（二队/B 队等）。
pub(crate) const LINKED_TEAMS_BEGIN: u64 = 0x30;
pub(crate) const LINKED_TEAMS_END: u64 = 0x38;

// ---------------------------------------------------------------------------
// 球队：球员列表
// ---------------------------------------------------------------------------

/// 球队对象内球员指针数组起止偏移。
pub(crate) const PLAYERS_BEGIN: u64 = 0x38;
pub(crate) const PLAYERS_END: u64 = 0x40;

// ---------------------------------------------------------------------------
// 球员对象类别与人员信息块偏移
// ---------------------------------------------------------------------------

/// 普通球员（ACTUAL_PLAYER）vtable 相对 fm.exe 的偏移。
pub(crate) const PLAYER_VTABLE: u64 = 0x5A4E958;
/// 球员兼职员（ACTUAL_PLAYER_AND_NON_PLAYER）vtable 相对 fm.exe 的偏移。
pub(crate) const PLAYER_COACH_VTABLE: u64 = 0x5C7E798;
/// 虚拟球员（占位对象，无真实数据）vtable，读取时跳过。
pub(crate) const VIRTUAL_PLAYER_VTABLE: u64 = 0x5C7D028;
/// 球员兼职员人员信息块相对普通球员的后移量；球员部分（属性、CA/PA 等）不后移。
///
/// 上游 FM24 schema 的 `player_coach_shift` 为 0（未映射），不能用；实机确认是 0xF0。
pub(crate) const PLAYER_COACH_SHIFT: u64 = 0xF0;

// ---------------------------------------------------------------------------
// 读档检测
// ---------------------------------------------------------------------------

/// fm.exe 内指向存档对象的静态指针偏移。
pub(crate) const SAVEGAME_ID_RVA: u64 = 0x63659C0;
/// 存档对象内读档次数的偏移，每次读档加 1（JSON 中名为 session_nonce_off）。
pub(crate) const SAVEGAME_LOADS_OFF: u64 = 0xA0;
