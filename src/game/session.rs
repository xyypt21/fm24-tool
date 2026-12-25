//! 游戏会话及人类主教练所控俱乐部的读取。

use anyhow::{Result, anyhow, bail};
use log::info;
use serde::Serialize;
use time::Date;

use super::Player;
use super::growth::{Progress, check_progress, raise_players_ca, read_save_mark};
use super::memory::{read_pointer_vector, read_u64};
use super::offsets;
use super::squad;
use crate::fields::resolve_sub_ptr;
use crate::game_version::{GameBuild, GameVersion};
use crate::process::FmProcess;

/// 阵型位置及该位置的首发人数。
const LINEUP_POSITIONS: [(&str, usize); 9] = [
    ("GK", 1),
    ("DL", 1),
    ("DC", 2),
    ("DR", 1),
    ("DM", 2),
    ("AML", 1),
    ("AMC", 1),
    ("AMR", 1),
    ("ST", 1),
];

/// 单个位置的候选球员，按先预期 CA、后预期 PA 的顺序排列。
#[derive(Clone, Debug, Serialize)]
pub(crate) struct LineupColumn {
    pub(crate) position: String,
    pub(crate) players: Vec<String>,
}

/// 与运行中的 FM24 建立的读取会话。
pub(crate) struct Session {
    fm: FmProcess,
    /// 上次观察到的游戏日期，用于检测月份推进。
    last_game_date: Date,
    /// 上次观察到的读档次数，用于检测是否读档。
    last_save: u64,
}

impl Session {
    /// 附加到运行中的 FM24，校验游戏版本并记录当前游戏日期与读档次数。
    pub(crate) fn attach() -> Result<Self> {
        let fm = FmProcess::attach().map_err(anyhow::Error::msg)?;
        validate_build(fm.build)?;
        let today = fm.game_date().ok_or_else(|| anyhow!("无法读取游戏日期"))?;
        let last_game_date = squad::calendar_date(today)?;
        let last_save = read_save_mark(&fm)?;
        Ok(Self {
            fm,
            last_game_date,
            last_save,
        })
    }

    /// 复用已附加的进程读取人类主教练所控俱乐部名称、候选阵容及可提升 CA 的球员；
    /// 月份推进时提升球员 CA，检测到读档时只重置月份基准，等新档进入下个月才提升。
    ///
    /// 沿 fm.exe + root -> 容器 -> 主教练指针数组（仅 1 项）定位人类主教练，
    /// 再按主教练 -> employment -> team -> club 读取所控俱乐部全名及球员。
    pub(crate) fn read_club(&mut self) -> Result<(String, Vec<LineupColumn>, Vec<Player>)> {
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
        let mut growable_players: Vec<Player> =
            players.into_iter().filter(Player::can_grow_ca).collect();
        let save = read_save_mark(fm)?;
        match check_progress(self.last_save, save, self.last_game_date, game_date)? {
            Progress::Unchanged => {}
            Progress::Reloaded => {
                info!(
                    "检测到读档：读档次数 {} -> {save}，重置月份基准",
                    self.last_save
                );
                self.last_save = save;
            }
            Progress::MonthAdvanced => {
                let raised = raise_players_ca(fm, &mut growable_players)?;
                info!(
                    "月份推进：{:04}-{:02} -> {:04}-{:02}，提升 {raised} 名球员 CA +1",
                    self.last_game_date.year(),
                    self.last_game_date.month() as u8,
                    game_date.year(),
                    game_date.month() as u8
                );
            }
        }
        self.last_game_date = game_date;
        let lineup = build_lineup(&growable_players);
        Ok((name, lineup, growable_players))
    }
}

/// 按位置从可提升球员中挑选候选阵容；同一球员可出现在多个位置。
///
/// 阵型包含 11 个位置：1GK、1DL、2DC、1DR、2DM、1AML、1AMC、1AMR、1ST。
/// 门将固定 2 个空位，其他位置空位数为人数 * 2 + 2；
/// 每个位置先按预期 CA 挑选“空位数 - 1”人，再从未选中球员中选预期 PA 最高的人。
fn build_lineup(players: &[Player]) -> Vec<LineupColumn> {
    LINEUP_POSITIONS
        .iter()
        .map(|&(position, count)| {
            let slots = if position == "GK" { 2 } else { count * 2 + 2 };
            let mut candidates: Vec<&Player> = players
                .iter()
                .filter(|player| player.positions.iter().any(|p| p == position))
                .collect();
            candidates.sort_by(|a, b| {
                b.ca_expected
                    .cmp(&a.ca_expected)
                    .then_with(|| b.pa_expected.cmp(&a.pa_expected))
                    .then_with(|| a.name.cmp(&b.name))
            });
            let split = candidates.len().min(slots - 1);
            let rest = candidates.split_off(split);
            let mut picked: Vec<String> = candidates
                .into_iter()
                .map(|player| player.name.clone())
                .collect();
            if let Some(best_pa) = rest.into_iter().max_by(|a, b| {
                a.pa_expected
                    .cmp(&b.pa_expected)
                    .then_with(|| a.ca_expected.cmp(&b.ca_expected))
                    .then_with(|| b.name.cmp(&a.name))
            }) {
                picked.push(best_pa.name.clone());
            }
            LineupColumn {
                position: position.to_string(),
                players: picked,
            }
        })
        .collect()
}

/// 仅接受上游已记录并校验过指纹的 FM24 Epic 构建。
fn validate_build(build: GameBuild) -> Result<()> {
    if build == GameBuild::FM24_EPIC {
        return Ok(());
    }
    if build.version() != GameVersion::Fm24 {
        bail!("仅支持 FM24，当前为 {}", build.display_name());
    }
    bail!(
        "不支持的 FM24 构建：schema={}, fingerprint=0x{:016X}（仅支持 FM24_EPIC）",
        build.schema_name(),
        build.fingerprint()
    );
}

#[cfg(test)]
mod tests;
