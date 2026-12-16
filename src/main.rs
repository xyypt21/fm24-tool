//! Print the full name of the club controlled by the human manager in FM24.
//! Upstream fm-editor sources are consumed via git submodule `upstream/fm-editor`
//! and included unchanged with `#[path]`; this crate only adds the small
//! process layer in `src/process/` and the club lookup below.

#[path = "../upstream/fm-editor/src/fields/mod.rs"]
mod fields;
#[path = "../upstream/fm-editor/src/game_date.rs"]
mod game_date;
#[path = "../upstream/fm-editor/src/game_version.rs"]
mod game_version;
#[path = "../upstream/fm-editor/src/person.rs"]
mod person;
#[path = "../upstream/fm-editor/src/player.rs"]
mod player;
#[path = "../upstream/fm-editor/src/staff.rs"]
mod staff;

#[path = "../upstream/fm-editor/src/bridge/mod.rs"]
mod bridge;
#[path = "../upstream/fm-editor/src/cache.rs"]
mod cache;
#[path = "../upstream/fm-editor/src/club.rs"]
mod club;
#[path = "../upstream/fm-editor/src/club_policy.rs"]
mod club_policy;
#[path = "../upstream/fm-editor/src/process/mod.rs"]
mod process;

use game_version::GameVersion;
use process::FmProcess;

fn valid_ptr(p: u64) -> bool {
    p > 0x10000 && p < 0x7FFF_FFFF_FFFF
}

fn read_valid_ptr(fm: &FmProcess, addr: u64) -> Option<u64> {
    fm.read_u64(addr).ok().filter(|p| valid_ptr(*p))
}

/// Check the human-manager shape and resolve employment -> team -> club.
/// FM24 Epic can append platform account placeholders after the real manager
/// (CA/PA 100/200, no employment), so the employment chain is required.
fn manager_club(fm: &FmProcess, ptr: u64) -> Option<u64> {
    if !valid_ptr(ptr) {
        return None;
    }
    let schema = fm.schemas();
    let shift = schema.human_manager_shift;

    let vtable = fm.read_u64(ptr).ok()?;
    if vtable < fm.gp_base || vtable >= fm.gp_end {
        return None;
    }

    let ca = fm.read_u8(ptr + schema.offset_of("s_ca")? as u64).ok()?;
    let pa = fm.read_u8(ptr + schema.offset_of("s_pa")? as u64).ok()?;
    if ca == 0 || ca > 200 || pa == 0 || pa > 200 || pa < ca {
        return None;
    }

    let shifted = ptr + shift as u64;
    let name_ptr = fm.read_u64(shifted + schema.offset_of("s_name")? as u64).ok()?;
    let first_sub = fm
        .read_u64(shifted + schema.offset_of("s_name_first_sub")? as u64)
        .ok()?;
    if !valid_ptr(name_ptr) && !valid_ptr(first_sub) {
        return None;
    }

    if let Some(role_off) = schema.offset_of("s_role_ptr") {
        let role_ptr = read_valid_ptr(fm, shifted + role_off as u64)?;
        if fm.read_u8(role_ptr).ok()? == 0 {
            return None;
        }
    }

    let subs = schema.staff_sub_records;
    let employment = fields::resolve_sub_ptr(fm, shifted, "employment", subs)?;
    let _team = fields::resolve_sub_ptr(fm, employment, "team", subs)
        .or_else(|| read_valid_ptr(fm, employment + 0x10))?;
    fields::resolve_sub_ptr(fm, shifted, "club", subs)
}

fn controlled_club_name(fm: &FmProcess) -> Result<String, String> {
    let schema = fm.schemas();
    let addr = fm.addresses();
    let (data, _end, count) = fm.read_ptr_array(addr.rva_staff_data, addr.rva_staff_end)?;
    if count == 0 {
        return Err("staff array is empty (no save loaded?)".into());
    }

    for i in (0..count).rev() {
        let Ok(ptr) = fm.read_u64(data + i as u64 * 8) else {
            continue;
        };
        let Some(club) = manager_club(fm, ptr) else {
            continue;
        };
        let name_ptr = fm.read_u64(
            club + schema.offset_of("c_full_name").ok_or("c_full_name unmapped")? as u64,
        )?;
        let name = fm.read_fm_name(name_ptr)?;
        if !name.is_empty() {
            return Ok(name);
        }
    }
    Err("no valid employed human manager found in staff array (is a save loaded?)".into())
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let pid = args
        .iter()
        .position(|a| a == "--pid")
        .and_then(|i| args.get(i + 1))
        .and_then(|s| s.parse::<u32>().ok());

    let pids: Vec<u32> = match pid {
        Some(pid) => vec![pid],
        None => match process::running_games() {
            Ok(games) => games.into_iter().map(|g| g.pid).collect(),
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1);
            }
        },
    };

    let mut names = Vec::new();
    let mut failed = false;
    for pid in pids {
        let fm = match FmProcess::attach_pid(pid) {
            Ok(fm) => fm,
            Err(e) => {
                eprintln!("pid {pid}: {e}");
                failed = true;
                continue;
            }
        };
        if fm.build.version() != GameVersion::Fm24 {
            eprintln!(
                "pid {pid}: only FM24 is supported (found {})",
                fm.build.version().display_name()
            );
            failed = true;
            continue;
        }
        match controlled_club_name(&fm) {
            Ok(name) => names.push(name),
            Err(e) => {
                eprintln!("pid {pid}: {e}");
                failed = true;
            }
        }
    }

    for name in &names {
        println!("{name}");
    }
    if failed && names.is_empty() {
        std::process::exit(1);
    }
}
