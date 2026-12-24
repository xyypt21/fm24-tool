//! 全部内存偏移来源：本项目补充常量与上游 schema 字段偏移。
//!
//! 上游 schema 已定义的偏移（人类主教练位移、俱乐名字段等）直接从
//! `fm.schemas()` 获取，补充常量来自 fm_offsets_info.json 的
//! human_manager_chain 以及实机内存确认。

use anyhow::{Result, anyhow};

use crate::fields::fm24::FM24;
use crate::fields::{Category, Entity};

/// fm.exe 模块相对偏移：指向人类主教练容器对象。
const MANAGER_ROOT: u64 = 0x6365118;
/// 容器对象内主教练指针数组起止偏移（数组只有 1 个元素：人类主教练对象）。
const MANAGER_VEC_BEGIN: u64 = 0x18;
const MANAGER_VEC_END: u64 = 0x20;
/// 俱乐部对象内自有球队指针数组起止偏移（一线队、青年队等）。
const TEAMS_BEGIN: u64 = 0x18;
const TEAMS_END: u64 = 0x20;
/// 俱乐部对象内关联球队指针数组起止偏移（二队/B 队等）。
const LINKED_TEAMS_BEGIN: u64 = 0x30;
const LINKED_TEAMS_END: u64 = 0x38;
/// 球队对象内球员指针数组起止偏移。
const PLAYERS_BEGIN: u64 = 0x38;
const PLAYERS_END: u64 = 0x40;
/// 普通球员（ACTUAL_PLAYER）vtable 相对 fm.exe 的偏移。
const PLAYER_VTABLE: u64 = 0x5A4E958;
/// 球员兼职员（ACTUAL_PLAYER_AND_NON_PLAYER）vtable 相对 fm.exe 的偏移。
const PLAYER_COACH_VTABLE: u64 = 0x5C7E798;
/// 虚拟球员（占位对象，无真实数据）vtable 相对 fm.exe 的偏移。
const VIRTUAL_PLAYER_VTABLE: u64 = 0x5C7D028;
/// 球员兼职员人员信息块相对普通球员的后移量；球员部分（CA/PA 等）不后移。
const PLAYER_COACH_SHIFT: u64 = 0xF0;

/// 本轮读取所需的全部偏移。
#[derive(Debug)]
pub(crate) struct Offsets {
    /// fm.exe 模块相对偏移：指向人类主教练容器对象。
    pub(crate) manager_root: u64,
    /// 容器对象内主教练指针数组起止偏移。
    pub(crate) manager_vec_begin: u64,
    pub(crate) manager_vec_end: u64,
    /// 人类主教练身份块相对主教练对象的位移。
    pub(crate) human_manager_shift: u64,
    /// 俱乐部全名字段 `c_full_name` 的偏移。
    pub(crate) club_name_offset: u64,
    /// 俱乐部对象内自有球队指针数组起止偏移。
    pub(crate) teams_begin: u64,
    pub(crate) teams_end: u64,
    /// 俱乐部对象内关联球队指针数组起止偏移。
    pub(crate) linked_teams_begin: u64,
    pub(crate) linked_teams_end: u64,
    /// 球队对象内球员指针数组起止偏移。
    pub(crate) players_begin: u64,
    pub(crate) players_end: u64,
    /// 三类球员对象 vtable 相对 fm.exe 的偏移。
    pub(crate) player_vtable: u64,
    pub(crate) player_coach_vtable: u64,
    pub(crate) virtual_player_vtable: u64,
    /// 球员兼职员人员信息块的后移量。
    pub(crate) player_coach_shift: u64,
    /// 球员能力值与生日字段偏移。
    pub(crate) ca_offset: u64,
    pub(crate) pa_offset: u64,
    pub(crate) dob_offset: u64,
    /// 位置字段的显示缩写与熟悉度字节偏移，顺序取自 FM24 schema。
    pub(crate) positions: Vec<(&'static str, u64)>,
}

impl Offsets {
    /// 汇总本轮读取所需偏移：补充常量与 FM24 静态 schema 字段偏移。
    pub(crate) fn new() -> Result<Self> {
        let positions = FM24
            .fields_for_category(Entity::Player, Category::Positions)
            .into_iter()
            .map(|field| {
                let offset = field
                    .offset
                    .ok_or_else(|| anyhow!("{} 未映射", field.key))?
                    .offset();
                Ok((field.label, offset))
            })
            .collect::<Result<Vec<_>>>()?;
        Ok(Self {
            manager_root: MANAGER_ROOT,
            manager_vec_begin: MANAGER_VEC_BEGIN,
            manager_vec_end: MANAGER_VEC_END,
            human_manager_shift: FM24.human_manager_shift as u64,
            club_name_offset: lookup_schema_offset("c_full_name")?,
            teams_begin: TEAMS_BEGIN,
            teams_end: TEAMS_END,
            linked_teams_begin: LINKED_TEAMS_BEGIN,
            linked_teams_end: LINKED_TEAMS_END,
            players_begin: PLAYERS_BEGIN,
            players_end: PLAYERS_END,
            player_vtable: PLAYER_VTABLE,
            player_coach_vtable: PLAYER_COACH_VTABLE,
            virtual_player_vtable: VIRTUAL_PLAYER_VTABLE,
            player_coach_shift: PLAYER_COACH_SHIFT,
            ca_offset: lookup_schema_offset("p_ca")?,
            pa_offset: lookup_schema_offset("p_pa")?,
            dob_offset: lookup_schema_offset("p_dob")?,
            positions,
        })
    }
}

/// 从上游 FM24 schema 查找字段偏移；字段未映射时报错。
fn lookup_schema_offset(field: &str) -> Result<u64> {
    FM24.offset_of(field)
        .map(|offset| offset as u64)
        .ok_or_else(|| anyhow!("{field} 未映射"))
}
