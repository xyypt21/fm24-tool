//! FM24 读取流程：附加进程 -> 主教练所控制的俱乐部。

mod date;
mod growth;
mod manager;
mod memory;
mod squad;

use anyhow::{Result, anyhow, bail};
use log::{info, warn};
use time::Date;

use crate::game_version::GameVersion;
use crate::model::Player;
use crate::offsets::{SAVEGAME_ID_RVA, SAVEGAME_LOADS_OFF};
use crate::process::FmProcess;

/// 从上游 schema 读取字段偏移；字段未映射时报错。
fn schema_offset(fm: &FmProcess, field: &str) -> Result<usize> {
    fm.schemas()
        .offset_of(field)
        .ok_or_else(|| anyhow!("{field} 未映射"))
}

/// 读取当前读档次数；地址无效、读取失败或次数为 0 时报错。
fn read_save_mark(fm: &FmProcess) -> Result<u64> {
    let static_addr = fm
        .gp_base
        .checked_add(SAVEGAME_ID_RVA)
        .ok_or_else(|| anyhow!("读档标识地址溢出"))?;
    let object = memory::read_u64(fm, static_addr)?;
    if !(0x10000..0x7FFF_FFFF_FFFF).contains(&object) {
        bail!("读档对象地址无效：0x{object:X}");
    }
    let loads_addr = object
        .checked_add(SAVEGAME_LOADS_OFF)
        .ok_or_else(|| anyhow!("读档次数地址溢出"))?;
    let loads = memory::read_u64(fm, loads_addr)?;
    if loads == 0 {
        bail!("读档次数为 0");
    }
    Ok(loads)
}

/// 与运行中 `fm.exe` 的复用会话：成功读取当前存档状态后创建，复用已附加的
/// 进程句柄，并保存上次观察到的月份基准与读档次数。
///
/// 任何读取失败都会在后台循环中丢弃会话，下次轮询重新附加。
pub(crate) struct Session {
    fm: FmProcess,
    /// 上次观察到的游戏日期，用于检测月份推进。
    last_game_date: Date,
    /// 上次观察到的读档次数，用于检测是否读档。
    last_save: u64,
}

impl Session {
    /// 附加到运行中的 `fm.exe`，校验游戏版本，并记录当前游戏月份与读档次数。
    ///
    /// 当前无法读取游戏日期（如主菜单）或读档次数时返回错误，调用方稍后重试。
    pub(crate) fn attach() -> Result<Self> {
        let fm = FmProcess::attach().map_err(anyhow::Error::msg)?;
        if fm.build.version() != GameVersion::Fm24 {
            warn!("当前游戏版本不是 FM24，拒绝读取");
            return Err(anyhow!(
                "仅支持 FM24，当前为 {}",
                fm.build.version().display_name()
            ));
        }
        let today = fm.game_date().ok_or_else(|| anyhow!("无法读取游戏日期"))?;
        let last_game_date = date::calendar_date(today)?;
        let last_save = read_save_mark(&fm)?;
        Ok(Self {
            fm,
            last_game_date,
            last_save,
        })
    }

    /// 检查游戏月份，推进 1 个月时提升所控俱乐部球员的 CA（不超过 PA），
    /// 并返回最新的俱乐部名称、球员及游戏日期。
    ///
    /// 若检测到读档（读档次数变化），将月份基准更新为新档当前月份，
    /// 本次不提升 CA，等新档进入下一个月才提升。
    pub(crate) fn advance_month(&mut self) -> Result<(String, Vec<Player>, Date)> {
        let today = self
            .fm
            .game_date()
            .ok_or_else(|| anyhow!("无法读取游戏日期"))?;
        let game_date = date::calendar_date(today)?;
        let (name, mut players) = manager::read_controlled_club(&self.fm, game_date)?;

        let save = read_save_mark(&self.fm)?;
        if save != self.last_save {
            info!(
                "检测到读档：读档次数 {} -> {save}，重置月份基准",
                self.last_save
            );
            self.last_save = save;
            self.last_game_date = game_date;
            return Ok((name, players, game_date));
        }

        growth::raise_ca_on_new_month(&self.fm, &mut players, game_date, &mut self.last_game_date)?;
        Ok((name, players, game_date))
    }
}
