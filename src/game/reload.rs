//! 读档检测：读取游戏记录的读档次数。

use anyhow::{Result, anyhow, bail};

use super::memory::read_u64;
use crate::offsets::{SAVEGAME_ID_RVA, SAVEGAME_LOADS_OFF};
use crate::process::FmProcess;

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
