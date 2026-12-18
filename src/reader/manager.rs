//! 人类主教练所控制俱乐部的读取。

use anyhow::{Result, anyhow};

use super::{pointer::read_pointer_vector, squad};
use crate::game_date::GameDate;
use crate::model::Player;
use crate::offsets::Offsets;
use crate::process::FmProcess;

/// 通过全局指针链直接读取人类主教练对象地址。
fn read_manager_address(fm: &FmProcess, offsets: &Offsets) -> Result<u64> {
    // fm.exe + root -> 容器 -> 主教练指针数组（仅 1 项） -> 主教练对象。
    let root = fm.gp_base + offsets.manager_root;
    let container = fm.read_u64(root).map_err(anyhow::Error::msg)?;
    let managers = read_pointer_vector(
        fm,
        container,
        offsets.manager_vec_begin,
        offsets.manager_vec_end,
        "人类主教练",
    )?;
    match managers.as_slice() {
        [manager] => Ok(*manager),
        _ => Err(anyhow!(
            "人类主教练指针表异常：期望 1 项，实际 {} 项",
            managers.len()
        )),
    }
}

/// 读取人类主教练所控制俱乐部的全名及全部球员。
///
/// 先沿 `主教练 -> employment -> team -> club` 定位俱乐部，再遍历
/// 俱乐部下属全部球队，合并球员。
pub(crate) fn read_controlled_club(
    fm: &FmProcess,
    offsets: &Offsets,
    today: GameDate,
) -> Result<(String, Vec<Player>)> {
    let manager = read_manager_address(fm, offsets)?;
    let employment = fm
        .read_u64(manager + offsets.manager_shift + offsets.employment)
        .map_err(anyhow::Error::msg)?;
    let team = fm
        .read_u64(employment + offsets.team)
        .map_err(anyhow::Error::msg)?;
    let club = fm
        .read_u64(team + offsets.club)
        .map_err(anyhow::Error::msg)?;

    let name_ptr = fm
        .read_u64(club + offsets.club_name)
        .map_err(anyhow::Error::msg)?;
    let name = fm.read_fm_name(name_ptr).map_err(anyhow::Error::msg)?;
    let players = squad::read_club_players(fm, club, offsets, today)?;
    Ok((name, players))
}
