//! 人类主教练所控制俱乐部的读取。

use anyhow::{Result, anyhow, bail};

use crate::fields::resolve_sub_ptr;
use crate::game_version::GameVersion;
use crate::memory::{checked_add, lookup_schema_offset, read_pointer_vector, read_u64};
use crate::offsets::{MANAGER_ROOT, MANAGER_VEC_BEGIN, MANAGER_VEC_END};
use crate::process::FmProcess;

/// 附加到运行中的 FM24，并读取人类主教练所控制俱乐部的全名。
pub fn read_controlled_club_name() -> Result<String> {
    let fm = FmProcess::attach().map_err(anyhow::Error::msg)?;
    if fm.build.version() != GameVersion::Fm24 {
        bail!("仅支持 FM24，当前为 {}", fm.build.version().display_name());
    }
    read_club_name(&fm)
}

/// 沿 fm.exe + root -> 容器 -> 主教练指针数组（仅 1 项）定位人类主教练，
/// 再按主教练 -> employment -> team -> club 读取所控俱乐部全名。
fn read_club_name(fm: &FmProcess) -> Result<String> {
    let root = checked_add(fm.gp_base, MANAGER_ROOT, "主教练根指针")?;
    let container = read_u64(fm, root)?;
    let managers = read_pointer_vector(
        fm,
        container,
        MANAGER_VEC_BEGIN,
        MANAGER_VEC_END,
        "人类主教练",
    )?;
    let manager = match managers.as_slice() {
        [manager] => *manager,
        _ => {
            bail!(
                "人类主教练指针表异常：期望 1 项，实际 {} 项",
                managers.len()
            )
        }
    };

    let schema = fm.schemas();
    let manager_base = checked_add(
        manager,
        schema.human_manager_shift as u64,
        "人类主教练身份块",
    )?;
    // 上游 resolve_sub_ptr 按子记录父子链一次解析 employment -> team -> club。
    let club = resolve_sub_ptr(fm, manager_base, "club", schema.staff_sub_records)
        .ok_or_else(|| anyhow!("无法解析人类主教练的 club"))?;
    let name_offset = lookup_schema_offset(fm, "c_full_name")?;
    let name_ptr = read_u64(fm, checked_add(club, name_offset, "俱乐部全名")?)?;
    fm.read_fm_name(name_ptr).map_err(anyhow::Error::msg)
}
