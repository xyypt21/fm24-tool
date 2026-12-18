//! 人类主教练所控制俱乐部的读取。

use anyhow::{Result, anyhow};

use super::{pointer::read_pointer_vector, squad};
use crate::fields::resolve_sub_ptr;
use crate::game_date::GameDate;
use crate::model::Player;
use crate::offsets::{MANAGER_ROOT, MANAGER_VEC_BEGIN, MANAGER_VEC_END};
use crate::process::FmProcess;

/// 通过全局指针链直接读取人类主教练对象地址。
fn read_manager_address(fm: &FmProcess) -> Result<u64> {
    // fm.exe + root -> 容器 -> 主教练指针数组（仅 1 项） -> 主教练对象。
    let root = fm.gp_base + MANAGER_ROOT;
    let container = fm.read_u64(root).map_err(anyhow::Error::msg)?;
    let managers = read_pointer_vector(
        fm,
        container,
        MANAGER_VEC_BEGIN,
        MANAGER_VEC_END,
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
/// 俱乐部下属全部球队，合并球员。主教练位移与子记录偏移取自上游 schema。
pub(crate) fn read_controlled_club(
    fm: &FmProcess,
    today: GameDate,
) -> Result<(String, Vec<Player>)> {
    let manager = read_manager_address(fm)?;
    let schema = fm.schemas();
    let subs = schema.staff_sub_records;
    let manager_base = manager
        .checked_add(schema.human_manager_shift as u64)
        .ok_or_else(|| anyhow!("人类主教练身份块地址溢出"))?;
    let employment = resolve_sub_ptr(fm, manager_base, "employment", subs)
        .ok_or_else(|| anyhow!("无法解析人类主教练的 employment"))?;
    let team = resolve_sub_ptr(fm, employment, "team", subs)
        .ok_or_else(|| anyhow!("无法解析 employment 的 team"))?;
    let club =
        resolve_sub_ptr(fm, team, "club", subs).ok_or_else(|| anyhow!("无法解析 team 的 club"))?;

    let name_offset = schema
        .offset_of("c_full_name")
        .ok_or_else(|| anyhow!("c_full_name 未映射"))? as u64;
    let name_ptr = fm
        .read_u64(club + name_offset)
        .map_err(anyhow::Error::msg)?;
    let name = fm.read_fm_name(name_ptr).map_err(anyhow::Error::msg)?;
    let players = squad::read_club_players(fm, club, today)?;
    Ok((name, players))
}
