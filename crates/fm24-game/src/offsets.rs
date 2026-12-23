//! 全部内存偏移来源：本项目补充常量与上游 schema 字段偏移。
//!
//! 上游 schema 已定义的偏移（人类主教练位移、俱乐名字段等）直接从
//! `fm.schemas()` 获取，补充常量来自 fm_offsets_info.json 的
//! human_manager_chain 以及实机内存确认。

use anyhow::{Result, anyhow};

use crate::process::FmProcess;

/// fm.exe 模块相对偏移：指向人类主教练容器对象。
const MANAGER_ROOT: u64 = 0x6365118;
/// 容器对象内主教练指针数组起止偏移（数组只有 1 个元素：人类主教练对象）。
const MANAGER_VEC_BEGIN: u64 = 0x18;
const MANAGER_VEC_END: u64 = 0x20;

/// 本轮读取所需的全部偏移。
#[derive(Clone, Copy, Debug)]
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
}

impl Offsets {
    /// 汇总本轮读取所需偏移：补充常量与从上游 schema 查询的字段偏移。
    pub(crate) fn new(fm: &FmProcess) -> Result<Self> {
        let schema = fm.schemas();
        Ok(Self {
            manager_root: MANAGER_ROOT,
            manager_vec_begin: MANAGER_VEC_BEGIN,
            manager_vec_end: MANAGER_VEC_END,
            human_manager_shift: schema.human_manager_shift as u64,
            club_name_offset: lookup_schema_offset(fm, "c_full_name")?,
        })
    }
}

/// 从上游 schema 查找字段偏移；字段未映射时报错。
fn lookup_schema_offset(fm: &FmProcess, field: &str) -> Result<u64> {
    fm.schemas()
        .offset_of(field)
        .map(|offset| offset as u64)
        .ok_or_else(|| anyhow!("{field} 未映射"))
}
