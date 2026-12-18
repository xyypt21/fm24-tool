//! 游戏内存基础读写：统一的错误转换与整数解码。

use anyhow::{Result, anyhow};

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
