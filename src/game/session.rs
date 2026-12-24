//! 游戏会话及人类主教练所控俱乐部的读取。

use anyhow::{Result, anyhow, bail};
use log::info;
use time::Date;

use super::Club;
use super::memory::{read_pointer_vector, read_u64};
use super::offsets;
use super::squad;
use crate::fields::resolve_sub_ptr;
use crate::game_version::GameVersion;
use crate::process::FmProcess;

/// 与运行中的 FM24 建立的读取会话。
pub(crate) struct Session {
    fm: FmProcess,
    /// 上次观察到的游戏日期，用于检测月份推进。
    last_game_date: Date,
}

impl Session {
    /// 附加到运行中的 FM24，校验游戏版本并记录当前游戏日期。
    pub(crate) fn attach() -> Result<Self> {
        let fm = attach_game().map_err(anyhow::Error::msg)?;
        if fm.build.version() != GameVersion::Fm24 {
            bail!("仅支持 FM24，当前为 {}", fm.build.version().display_name());
        }
        let today = fm.game_date().ok_or_else(|| anyhow!("无法读取游戏日期"))?;
        let last_game_date = squad::calendar_date(today)?;
        Ok(Self { fm, last_game_date })
    }

    /// 复用已附加的进程读取人类主教练所控俱乐部及球员，并在月份推进时输出日志。
    ///
    /// 沿 fm.exe + root -> 容器 -> 主教练指针数组（仅 1 项）定位人类主教练，
    /// 再按主教练 -> employment -> team -> club 读取所控俱乐部全名及球员。
    pub(crate) fn read_club(&mut self) -> Result<Club> {
        let fm = &self.fm;
        let root = fm.gp_base + offsets::MANAGER_ROOT;
        let container = read_u64(fm, root)?;
        let managers = read_pointer_vector(
            fm,
            container,
            offsets::MANAGER_VEC_BEGIN,
            offsets::MANAGER_VEC_END,
            "人类主教练",
        )?;
        let addr = match managers.as_slice() {
            [manager] => *manager,
            _ => {
                bail!(
                    "人类主教练指针表异常：期望 1 项，实际 {} 项",
                    managers.len()
                )
            }
        };

        let manager_base = addr + offsets::HUMAN_MANAGER_SHIFT;
        // 上游 resolve_sub_ptr 按子记录父子链一次解析 employment -> team -> club。
        let club = resolve_sub_ptr(fm, manager_base, "club", fm.schemas().staff_sub_records)
            .ok_or_else(|| anyhow!("无法解析人类主教练的 club"))?;
        let name_ptr = read_u64(fm, club + offsets::CLUB_NAME_OFFSET)?;
        let name = fm.read_fm_name(name_ptr).map_err(anyhow::Error::msg)?;
        let today = fm.game_date().ok_or_else(|| anyhow!("无法读取游戏日期"))?;
        let game_date = squad::calendar_date(today)?;
        let players = squad::read_players(fm, club, game_date)?;
        if month_advanced(self.last_game_date, game_date)? {
            info!(
                "月份推进：{:04}-{:02} -> {:04}-{:02}",
                self.last_game_date.year(),
                self.last_game_date.month() as u8,
                game_date.year(),
                game_date.month() as u8
            );
        }
        self.last_game_date = game_date;
        Ok(Club { name, players })
    }
}

/// 附加游戏进程；Windows 上临时屏蔽上游附加检测输出到 stderr 的日志。
fn attach_game() -> std::result::Result<FmProcess, String> {
    #[cfg(windows)]
    let _guard = StderrGuard::silence();
    FmProcess::attach()
}

/// 临时把标准错误重定向到 NUL，离开作用域时恢复。
#[cfg(windows)]
struct StderrGuard {
    previous: windows::Win32::Foundation::HANDLE,
    _nul: std::fs::File,
}

#[cfg(windows)]
impl StderrGuard {
    fn silence() -> Option<Self> {
        use std::fs::OpenOptions;
        use std::os::windows::io::AsRawHandle;
        use windows::Win32::Foundation::HANDLE;
        use windows::Win32::System::Console::{GetStdHandle, STD_ERROR_HANDLE, SetStdHandle};

        let previous = unsafe { GetStdHandle(STD_ERROR_HANDLE) }.ok()?;
        let nul = OpenOptions::new().write(true).open("NUL").ok()?;
        unsafe { SetStdHandle(STD_ERROR_HANDLE, HANDLE(nul.as_raw_handle())) }.ok()?;
        Some(Self {
            previous,
            _nul: nul,
        })
    }
}

#[cfg(windows)]
impl Drop for StderrGuard {
    fn drop(&mut self) {
        use windows::Win32::System::Console::{STD_ERROR_HANDLE, SetStdHandle};

        let _ = unsafe { SetStdHandle(STD_ERROR_HANDLE, self.previous) };
    }
}

/// 检查月份变化：同月返回 `Ok(false)`，恰好下个月返回 `Ok(true)`
/// （含 12 月到次年 1 月），其他变化报错。
fn month_advanced(previous: Date, current: Date) -> Result<bool> {
    let months = (current.year() - previous.year()) * 12 + i32::from(current.month() as u8)
        - i32::from(previous.month() as u8);
    match months {
        0 => Ok(false),
        1 => Ok(true),
        _ => bail!(
            "游戏月份变化异常：{:04}-{:02} -> {:04}-{:02}",
            previous.year(),
            previous.month() as u8,
            current.year(),
            current.month() as u8
        ),
    }
}

#[cfg(test)]
mod tests;
