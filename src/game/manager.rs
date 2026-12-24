//! 人类主教练及其所控俱乐部的读取。

use anyhow::{Result, anyhow, bail};

use crate::core::Club;
use crate::fields::resolve_sub_ptr;
use crate::process::FmProcess;

use super::memory::{read_pointer_vector, read_u64};
use super::offsets::Offsets;
use super::squad;

/// 沿 fm.exe + root -> 容器 -> 主教练指针数组（仅 1 项）定位人类主教练，
/// 再按主教练 -> employment -> team -> club 读取所控俱乐部全名及球员。
pub(crate) fn read_controlled_club(fm: &FmProcess) -> Result<Club> {
    let offsets = Offsets::new()?;
    let root = fm.gp_base + offsets.manager_root;
    let container = read_u64(fm, root)?;
    let managers = read_pointer_vector(
        fm,
        container,
        offsets.manager_vec_begin,
        offsets.manager_vec_end,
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

    let manager_base = addr + offsets.human_manager_shift;
    // 上游 resolve_sub_ptr 按子记录父子链一次解析 employment -> team -> club。
    let club = resolve_sub_ptr(fm, manager_base, "club", fm.schemas().staff_sub_records)
        .ok_or_else(|| anyhow!("无法解析人类主教练的 club"))?;
    let name_ptr = read_u64(fm, club + offsets.club_name_offset)?;
    let name = fm.read_fm_name(name_ptr).map_err(anyhow::Error::msg)?;
    let players = squad::read_players(fm, club, &offsets)?;
    Ok(Club {
        addr: club,
        name,
        players,
    })
}
