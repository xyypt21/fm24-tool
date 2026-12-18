//! 游戏内存读取：基础类型、指针数组、schema 偏移与读档次数。

use anyhow::{Result, anyhow, bail};

use crate::offsets::{SAVEGAME_ID_RVA, SAVEGAME_LOADS_OFF};
use crate::process::FmProcess;

/// 读取指定地址的指定长度字节。
pub(super) fn read_bytes(fm: &FmProcess, addr: u64, len: usize) -> Result<Vec<u8>> {
    fm.read_bytes(addr, len).map_err(anyhow::Error::msg)
}

/// 读取指定地址的 u16。
pub(super) fn read_u16(fm: &FmProcess, addr: u64) -> Result<u16> {
    let buf = read_bytes(fm, addr, 2)?;
    Ok(u16::from_le_bytes([buf[0], buf[1]]))
}

/// 读取指定地址的 u64。
pub(super) fn read_u64(fm: &FmProcess, addr: u64) -> Result<u64> {
    fm.read_u64(addr).map_err(anyhow::Error::msg)
}

/// 从上游 schema 读取字段偏移；字段未映射时报错。
pub(super) fn schema_offset(fm: &FmProcess, field: &str) -> Result<usize> {
    fm.schemas()
        .offset_of(field)
        .ok_or_else(|| anyhow!("{field} 未映射"))
}

/// 读取当前读档次数；地址无效、读取失败或次数为 0 时报错。
pub(super) fn read_save_mark(fm: &FmProcess) -> Result<u64> {
    let static_addr = fm
        .gp_base
        .checked_add(SAVEGAME_ID_RVA)
        .ok_or_else(|| anyhow!("读档标识地址溢出"))?;
    let object = read_u64(fm, static_addr)?;
    if !(0x10000..0x7FFF_FFFF_FFFF).contains(&object) {
        bail!("读档对象地址无效：0x{object:X}");
    }
    let loads_addr = object
        .checked_add(SAVEGAME_LOADS_OFF)
        .ok_or_else(|| anyhow!("读档次数地址溢出"))?;
    let loads = read_u64(fm, loads_addr)?;
    if loads == 0 {
        bail!("读档次数为 0");
    }
    Ok(loads)
}

/// 读取 `base + begin_off` 到 `base + end_off` 的指针数组；空数组返回空列表。
pub(super) fn read_pointer_vector(
    fm: &FmProcess,
    base: u64,
    begin_off: u64,
    end_off: u64,
    label: &str,
) -> Result<Vec<u64>> {
    let begin = read_u64(fm, base + begin_off)?;
    let end = read_u64(fm, base + end_off)?;
    if begin == 0 && end == 0 {
        return Ok(Vec::new());
    }
    if begin == 0 || end < begin || (end - begin) % 8 != 0 {
        return Err(anyhow!(
            "{label}指针表异常：begin=0x{begin:X}, end=0x{end:X}"
        ));
    }
    let count = ((end - begin) / 8) as usize;
    let mut values = Vec::with_capacity(count);
    for index in 0..count {
        values.push(read_u64(fm, begin + index as u64 * 8)?);
    }
    Ok(values)
}
