//! FM24 补充内存偏移常量（FM24 24.4.2+2081827，Epic schema FM24_EPIC）。
//!
//! 上游 schema 已定义的偏移（人类主教练位移、employment/team/club 子记录、
//! 俱乐部全名字段）直接从 `fm.schemas()` 获取，这里只保留上游未覆盖或与实机不一致的偏移。
//!
//! 来源：fm_offsets_info.json 的 human_manager_chain，以及实机内存确认。

use anyhow::{Result, anyhow};

use crate::process::FmProcess;

/// fm.exe 模块相对偏移：指向人类主教练容器对象。
pub(crate) const MANAGER_ROOT: u64 = 0x6365118;
/// 容器对象内主教练指针数组起止偏移（数组只有 1 个元素：人类主教练对象）。
pub(crate) const MANAGER_VEC_BEGIN: u64 = 0x18;
pub(crate) const MANAGER_VEC_END: u64 = 0x20;

/// 从上游 schema 查找字段偏移；字段未映射时报错。
pub(super) fn lookup_schema_offset(fm: &FmProcess, field: &str) -> Result<u64> {
    fm.schemas()
        .offset_of(field)
        .map(|offset| offset as u64)
        .ok_or_else(|| anyhow!("{field} 未映射"))
}
