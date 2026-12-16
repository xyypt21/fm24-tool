//! FM24 读取流程：附加进程 -> 主教练所控制的俱乐部。

mod manager;
mod month;
mod save;
mod squad;

use anyhow::{Result, anyhow};
use log::{info, warn};
use time::Date;

use crate::game_version::GameVersion;
use crate::model::Player;
use crate::offsets::Offsets;
use crate::process::FmProcess;

/// 读取 `base + begin_off` 到 `base + end_off` 的指针数组；空数组返回空列表。
fn read_pointer_vector(
    fm: &FmProcess,
    base: u64,
    begin_off: u64,
    end_off: u64,
    label: &str,
) -> Result<Vec<u64>> {
    let begin = fm.read_u64(base + begin_off).map_err(anyhow::Error::msg)?;
    let end = fm.read_u64(base + end_off).map_err(anyhow::Error::msg)?;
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
        values.push(
            fm.read_u64(begin + index as u64 * 8)
                .map_err(anyhow::Error::msg)?,
        );
    }
    Ok(values)
}

/// 与运行中 `fm.exe` 的复用会话：只附加一次，后续请求复用已打开的句柄。
pub(crate) struct Session {
    fm: FmProcess,
    /// 上次观察到的游戏日期，用于检测月份推进。
    last_game_date: Option<Date>,
    /// 上次观察到的存档标识，用于检测是否读档。
    last_save: Option<save::SaveMark>,
}

impl Session {
    /// 附加到运行中的 `fm.exe`，并校验游戏版本。
    pub(crate) fn attach() -> Result<Self> {
        let fm = FmProcess::attach().map_err(anyhow::Error::msg)?;
        if fm.build.version() != GameVersion::Fm24 {
            warn!("当前游戏版本不是 FM24，拒绝读取");
            return Err(anyhow!(
                "仅支持 FM24，当前为 {}",
                fm.build.version().display_name()
            ));
        }
        Ok(Self {
            fm,
            last_game_date: None,
            last_save: None,
        })
    }

    /// 检查已附加的 `fm.exe` 是否仍在运行。
    pub(crate) fn is_alive(&self) -> bool {
        self.fm.read_u8(self.fm.gp_base).is_ok()
    }

    /// 只读获取当前状态：俱乐部全名、全部球员及游戏日期。
    pub(crate) fn read_state(&self) -> Result<(String, Vec<Player>, String)> {
        let offsets = Offsets::load()?;
        let (name, players) = manager::read_controlled_club(&self.fm, offsets)?;
        let game_date = match self.fm.game_date() {
            Some(date) => {
                let date = month::calendar_date(date)?;
                format!(
                    "{:04}-{:02}-{:02}",
                    date.year(),
                    date.month() as u8,
                    date.day()
                )
            }
            None => String::new(),
        };
        Ok((name, players, game_date))
    }

    /// 检查游戏月份，推进 1 个月时提升所控俱乐部球员的 CA（不超过 PA）。
    ///
    /// 若检测到读档（读档次数变化），先重置月份基准，
    /// 本次不提升 CA，等新档进入下一个月才提升。
    pub(crate) fn advance_month(&mut self) -> Result<()> {
        let offsets = Offsets::load()?;
        if let Some(current) = save::read_save_mark(&self.fm, offsets) {
            if let Some(previous) = self.last_save.filter(|previous| *previous != current) {
                info!(
                    "检测到读档：读档次数 {} -> {}，重置月份基准",
                    previous.loads, current.loads
                );
                self.last_game_date = None;
            }
            self.last_save = Some(current);
        }
        let (_, mut players) = manager::read_controlled_club(&self.fm, offsets)?;
        month::raise_ca_on_new_month(&self.fm, &mut players, &mut self.last_game_date)
    }
}
