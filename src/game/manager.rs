//! 人类主教练所控制俱乐部的读取。

use anyhow::{Result, anyhow};

use super::memory::{lookup_schema_offset, read_pointer_vector, read_u64};
use super::squad;
use crate::fields::resolve_sub_ptr;
use crate::model::Player;
use crate::offsets::{MANAGER_ROOT, MANAGER_VEC_BEGIN, MANAGER_VEC_END};
use crate::process::FmProcess;
use crate::settings::Settings;
use time::Date;

/// 通过全局指针链直接读取人类主教练对象地址。
fn read_manager_address(fm: &FmProcess) -> Result<u64> {
    // fm.exe + root -> 容器 -> 主教练指针数组（仅 1 项） -> 主教练对象。
    let root = fm.gp_base + MANAGER_ROOT;
    let container = read_u64(fm, root)?;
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
    today: Date,
    settings: &Settings,
) -> Result<(String, Vec<Player>)> {
    let manager = read_manager_address(fm)?;
    let schema = fm.schemas();
    let subs = schema.staff_sub_records;
    let manager_base = manager
        .checked_add(schema.human_manager_shift as u64)
        .ok_or_else(|| anyhow!("人类主教练身份块地址溢出"))?;
    // 上游 resolve_sub_ptr 按子记录父子链一次解析 employment -> team -> club。
    let club = resolve_sub_ptr(fm, manager_base, "club", subs)
        .ok_or_else(|| anyhow!("无法解析人类主教练的 club"))?;

    let name_offset = lookup_schema_offset(fm, "c_full_name")? as u64;
    let name_ptr = read_u64(fm, club + name_offset)?;
    let name = fm.read_fm_name(name_ptr).map_err(anyhow::Error::msg)?;
    let players = squad::read_club_players(fm, club, today, settings)?;
    Ok((name, players))
}
