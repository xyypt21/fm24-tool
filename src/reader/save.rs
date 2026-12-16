//! 读档检测：读取游戏记录的读档次数。

use crate::offsets::Offsets;
use crate::process::FmProcess;

/// 存档标识：读档次数，每次读档加 1。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct SaveMark {
    pub(super) loads: u64,
}

/// 读取当前读档次数；读取失败或为 0 时返回 `None`。
pub(super) fn read_save_mark(fm: &FmProcess, offsets: &Offsets) -> Option<SaveMark> {
    let static_addr = fm.gp_base.checked_add(offsets.savegame_id_rva)?;
    let object = fm.read_u64(static_addr).ok()?;
    if !(0x10000..0x7FFF_FFFF_FFFF).contains(&object) {
        return None;
    }
    let loads = fm
        .read_u64(object.checked_add(offsets.savegame_loads_off)?)
        .ok()?;
    (loads != 0).then_some(SaveMark { loads })
}
