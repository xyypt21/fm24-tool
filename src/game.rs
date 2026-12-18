//! FM24 读取流程：附加进程 -> 主教练所控制的俱乐部。

mod age;
mod growth;
mod manager;
mod month;
mod pointer;
mod reload;
mod squad;

use anyhow::{Result, anyhow};
use log::{info, warn};
use time::Date;

use crate::game_date::GameDate;
use crate::game_version::GameVersion;
use crate::model::Player;
use crate::process::FmProcess;

/// 读取当前游戏内日期及对应的日历日期。
fn current_date(fm: &FmProcess) -> Result<(GameDate, Date)> {
    let today = fm.game_date().ok_or_else(|| anyhow!("无法读取游戏日期"))?;
    let date = month::calendar_date(today)?;
    Ok((today, date))
}

/// 与运行中 `fm.exe` 的复用会话：只附加一次，后续请求复用已打开的句柄。
pub(crate) struct Session {
    fm: FmProcess,
    /// 上次观察到的游戏日期，用于检测月份推进。
    last_game_date: Date,
    /// 上次观察到的读档次数，用于检测是否读档。
    last_save: Option<u64>,
}

impl Session {
    /// 附加到运行中的 `fm.exe`，校验游戏版本，并记录当前游戏月份与读档次数。
    ///
    /// 当前无法读取游戏日期（如主菜单）时返回错误，调用方稍后重试附加。
    pub(crate) fn attach() -> Result<Self> {
        let fm = FmProcess::attach().map_err(anyhow::Error::msg)?;
        if fm.build.version() != GameVersion::Fm24 {
            warn!("当前游戏版本不是 FM24，拒绝读取");
            return Err(anyhow!(
                "仅支持 FM24，当前为 {}",
                fm.build.version().display_name()
            ));
        }
        let (_, last_game_date) = current_date(&fm)?;
        let last_save = reload::read_save_mark(&fm);
        Ok(Self {
            fm,
            last_game_date,
            last_save,
        })
    }

    /// 检查已附加的 `fm.exe` 是否仍在运行。
    pub(crate) fn is_alive(&self) -> bool {
        self.fm.read_u8(self.fm.gp_base).is_ok()
    }

    /// 检查游戏月份，推进 1 个月时提升所控俱乐部球员的 CA（不超过 PA），
    /// 并返回最新的俱乐部名称、球员及游戏日期。
    ///
    /// 若检测到读档（读档次数变化），将月份基准更新为新档当前月份，
    /// 本次不提升 CA，等新档进入下一个月才提升。
    pub(crate) fn advance_month(&mut self) -> Result<(String, Vec<Player>, Date)> {
        let (today, game_date) = current_date(&self.fm)?;
        let reloaded = if let Some(current) = reload::read_save_mark(&self.fm) {
            let previous = self.last_save.replace(current);
            let reloaded = previous.is_some_and(|previous| previous != current);
            if let Some(previous) = previous.filter(|previous| *previous != current) {
                info!("检测到读档：读档次数 {previous} -> {current}，重置月份基准");
            }
            if reloaded {
                self.last_game_date = game_date;
            }
            reloaded
        } else {
            false
        };
        let (name, mut players) = manager::read_controlled_club(&self.fm, today)?;
        if !reloaded {
            growth::raise_ca_on_new_month(
                &self.fm,
                &mut players,
                game_date,
                &mut self.last_game_date,
            )?;
        }
        Ok((name, players, game_date))
    }
}
