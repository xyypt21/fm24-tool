//! FM24 读取流程：附加进程 -> 主教练所控制的俱乐部。

mod date;
mod growth;
mod lineup;
mod manager;
mod memory;
mod squad;

pub(crate) use squad::POSITION_FIELDS;

use std::collections::HashMap;

use anyhow::{Result, anyhow};
use log::{info, warn};
use time::Date;

use crate::game_version::GameVersion;
use crate::model::{
    PLAYER_TABLE_HEADERS, PLAYER_TABLE_NAME, POSITION_TABLE_HEADERS, POSITION_TABLE_NAME, Player,
    Snapshot, Table,
};
use crate::process::FmProcess;
use crate::settings::Settings;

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
        let last_save = memory::read_save_mark(&fm)?;
        Ok(Self {
            fm,
            last_game_date,
            last_save,
        })
    }

    /// 刷新状态：读取游戏日期与所控俱乐部球员；每轮筛选能够提升 CA 的球员，
    /// 快照保留其游戏内实际 CA；只有月份推进 1 个月时才按年龄阈值提升球员 CA
    /// （每次提升 `ca_gain`，不超过各自阈值）并写回游戏内存。
    ///
    /// 若检测到读档（读档次数变化），将月份基准更新为新档当前月份，
    /// 本次不提升 CA，等新档进入下一个月才提升。
    pub(crate) fn refresh(&mut self, settings: &Settings) -> Result<Snapshot> {
        let today = self
            .fm
            .game_date()
            .ok_or_else(|| anyhow!("无法读取游戏日期"))?;
        let game_date = date::calendar_date(today)?;
        let (name, mut players) = manager::read_controlled_club(&self.fm, game_date)?;
        for player in &mut players {
            player.apply_growth_settings(settings);
        }
        let total_players = players.len();
        let mut preview = growth::preview_players(&players);

        let save = memory::read_save_mark(&self.fm)?;
        if save != self.last_save {
            info!(
                "检测到读档：读档次数 {} -> {save}，重置月份基准",
                self.last_save
            );
            self.last_save = save;
        } else if date::month_advanced(self.last_game_date, game_date)? {
            let raised = growth::raise_players_ca(&self.fm, &mut preview)?;
            info!(
                "月份推进：{:04}-{:02} -> {:04}-{:02}，提升 {raised} 名球员 CA +{}",
                self.last_game_date.year(),
                self.last_game_date.month() as u8,
                game_date.year(),
                game_date.month() as u8,
                settings.ca_gain
            );
            // 跨月时预览球员的 CA 已在内存中提升，把提升后的数据同步回全部球员再生成位置表。
            let raised: HashMap<u64, &Player> =
                preview.iter().map(|player| (player.addr, player)).collect();
            for player in &mut players {
                if let Some(updated) = raised.get(&player.addr) {
                    *player = (*updated).clone();
                }
            }
        }
        self.last_game_date = game_date;
        let position_table = lineup::build_position_table(&players, &settings.team_positions);
        Ok(Snapshot {
            name,
            player_table: Table::new(PLAYER_TABLE_NAME, &PLAYER_TABLE_HEADERS, preview),
            total_players,
            position_table: Table::new(
                POSITION_TABLE_NAME,
                &POSITION_TABLE_HEADERS,
                position_table,
            ),
            game_date,
        })
    }
}
