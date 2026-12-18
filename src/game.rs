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

/// 已观察到的游戏存档基准：上次成功读取的游戏月份与读档次数。
struct Baseline {
    /// 上次观察到的游戏日期，用于检测月份推进。
    last_game_date: Date,
    /// 上次观察到的读档次数，用于检测是否读档。
    last_save: u64,
}

/// 与运行中 `fm.exe` 的复用会话：只附加一次进程句柄，后续轮询复用。
///
/// 会话随 `fm.exe` 进程存活，不在主菜单或读取失败时丢弃；尚未读到存档状态
/// （或处于主菜单）时 `baseline` 为空，读取到后建立基准。
pub(crate) struct Session {
    fm: FmProcess,
    baseline: Option<Baseline>,
}

impl Session {
    /// 附加到运行中的 `fm.exe` 并校验游戏版本；不要求当前已进入存档。
    pub(crate) fn attach() -> Result<Self> {
        let fm = FmProcess::attach().map_err(anyhow::Error::msg)?;
        if fm.build.version() != GameVersion::Fm24 {
            warn!("当前游戏版本不是 FM24，拒绝读取");
            return Err(anyhow!(
                "仅支持 FM24，当前为 {}",
                fm.build.version().display_name()
            ));
        }
        Ok(Self { fm, baseline: None })
    }

    /// 检查已附加的 `fm.exe` 是否仍在运行。
    pub(crate) fn is_alive(&self) -> bool {
        self.fm.read_u8(self.fm.gp_base).is_ok()
    }

    /// 检查游戏月份，推进 1 个月时提升所控俱乐部球员的 CA（不超过 PA），
    /// 并返回最新的俱乐部名称、球员及游戏日期。
    ///
    /// 首次读取到存档状态时只建立月份基准，不提升 CA。
    ///
    /// 若检测到读档（读档次数变化），将月份基准更新为新档当前月份，
    /// 本次不提升 CA，等新档进入下一个月才提升。
    pub(crate) fn advance_month(&mut self) -> Result<(String, Vec<Player>, Date)> {
        let (today, game_date) = current_date(&self.fm)?;
        let save = reload::read_save_mark(&self.fm);
        let mut should_raise = false;
        match save {
            Some(loads) => {
                if let Some(baseline) = self.baseline.as_mut() {
                    if baseline.last_save != loads {
                        info!(
                            "检测到读档：读档次数 {} -> {loads}，重置月份基准",
                            baseline.last_save
                        );
                        baseline.last_save = loads;
                        baseline.last_game_date = game_date;
                    } else {
                        should_raise = true;
                    }
                } else {
                    self.baseline = Some(Baseline {
                        last_game_date: game_date,
                        last_save: loads,
                    });
                }
            }
            None if self.baseline.is_some() => should_raise = true,
            None => return Err(anyhow!("无法读取读档次数")),
        }
        let (name, mut players) = manager::read_controlled_club(&self.fm, today)?;
        if should_raise && let Some(baseline) = self.baseline.as_mut() {
            growth::raise_ca_on_new_month(
                &self.fm,
                &mut players,
                game_date,
                &mut baseline.last_game_date,
            )?;
        }
        Ok((name, players, game_date))
    }
}
