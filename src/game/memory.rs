//! 游戏内存读取基础函数：字节、整数与指针数组读取。

use anyhow::{Result, bail};

use super::offsets;
use crate::process::FmProcess;

/// 读取指定地址的指定长度字节。
pub(crate) fn read_bytes(fm: &FmProcess, addr: u64, len: usize) -> Result<Vec<u8>> {
    fm.read_bytes(addr, len).map_err(anyhow::Error::msg)
}

/// 写入指定地址的字节。
pub(crate) fn write_bytes(fm: &FmProcess, addr: u64, bytes: &[u8]) -> Result<()> {
    fm.write_bytes(addr, bytes).map_err(anyhow::Error::msg)
}

/// 读取指定地址的 u16。
pub(crate) fn read_u16(fm: &FmProcess, addr: u64) -> Result<u16> {
    let bytes = read_bytes(fm, addr, 2)?;
    Ok(u16::from_le_bytes([bytes[0], bytes[1]]))
}

/// 读取指定地址的 u64。
pub(crate) fn read_u64(fm: &FmProcess, addr: u64) -> Result<u64> {
    fm.read_u64(addr).map_err(anyhow::Error::msg)
}

/// 读取当前读档次数；地址无效、读取失败或次数为 0 时报错。
pub(crate) fn read_save_mark(fm: &FmProcess) -> Result<u64> {
    let object = read_u64(fm, fm.gp_base + offsets::SAVEGAME_OBJECT_RVA)?;
    if !(0x10000..0x7FFF_FFFF_FFFF).contains(&object) {
        bail!("存档对象地址无效：0x{object:X}");
    }
    let loads = read_u64(fm, object + offsets::SAVEGAME_LOADS_OFFSET)?;
    if loads == 0 {
        bail!("读档次数为 0");
    }
    Ok(loads)
}

/// 读取 `base + begin_off` 到 `base + end_off` 的指针数组；空数组返回空列表。
pub(crate) fn read_pointer_vector(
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
        bail!("{label}指针表异常：begin=0x{begin:X}, end=0x{end:X}");
    }
    let count = ((end - begin) / 8) as usize;
    let mut values = Vec::with_capacity(count);
    for index in 0..count {
        values.push(read_u64(fm, begin + index as u64 * 8)?);
    }
    Ok(values)
}
