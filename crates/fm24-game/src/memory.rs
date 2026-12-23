//! 游戏内存读取基础函数：指针数组与 schema 字段偏移。

use anyhow::{Result, anyhow, bail};

use crate::process::FmProcess;

/// 地址加上偏移；溢出时报错。
pub(super) fn checked_add(base: u64, offset: u64, label: &str) -> Result<u64> {
    base.checked_add(offset)
        .ok_or_else(|| anyhow!("{label}地址 0x{base:X} 加偏移 0x{offset:X} 溢出"))
}

/// 读取指定地址的 u64。
pub(super) fn read_u64(fm: &FmProcess, addr: u64) -> Result<u64> {
    fm.read_u64(addr).map_err(anyhow::Error::msg)
}

/// 从上游 schema 查找字段偏移；字段未映射时报错。
pub(super) fn lookup_schema_offset(fm: &FmProcess, field: &str) -> Result<u64> {
    fm.schemas()
        .offset_of(field)
        .map(|offset| offset as u64)
        .ok_or_else(|| anyhow!("{field} 未映射"))
}

/// 读取 `base + begin_off` 到 `base + end_off` 的指针数组；空数组返回空列表。
pub(super) fn read_pointer_vector(
    fm: &FmProcess,
    base: u64,
    begin_off: u64,
    end_off: u64,
    label: &str,
) -> Result<Vec<u64>> {
    let begin = read_u64(fm, checked_add(base, begin_off, label)?)?;
    let end = read_u64(fm, checked_add(base, end_off, label)?)?;
    if begin == 0 && end == 0 {
        return Ok(Vec::new());
    }
    if begin == 0 || end < begin || (end - begin) % 8 != 0 {
        bail!("{label}指针表异常：begin=0x{begin:X}, end=0x{end:X}");
    }
    let count = ((end - begin) / 8) as usize;
    let mut values = Vec::with_capacity(count);
    for index in 0..count {
        let entry = checked_add(begin, index as u64 * 8, label)?;
        values.push(read_u64(fm, entry)?);
    }
    Ok(values)
}
