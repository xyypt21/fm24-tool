//! 游戏会话：只附加一次 FM24 进程，供后台监控重复读取。

use anyhow::{Result, bail};

use crate::core::Club;
use crate::game_version::GameVersion;
use crate::process::FmProcess;

use super::manager::read_controlled_club;

/// 与运行中的 FM24 建立的读取会话。
pub(crate) struct Session {
    fm: FmProcess,
}

impl Session {
    /// 附加到运行中的 FM24，并校验游戏版本。
    pub(crate) fn attach() -> Result<Self> {
        let fm = FmProcess::attach().map_err(anyhow::Error::msg)?;
        if fm.build.version() != GameVersion::Fm24 {
            bail!("仅支持 FM24，当前为 {}", fm.build.version().display_name());
        }
        Ok(Self { fm })
    }

    /// 复用已附加的进程读取人类主教练所控俱乐部及球员。
    pub(crate) fn read_club(&self) -> Result<Club> {
        read_controlled_club(&self.fm)
    }
}
