//! 全部内存偏移来源。
//!
//! 固定常量来自实机内存确认；`c_full_name`、`p_ca`、`p_pa`、`p_dob`、
//! `HUMAN_MANAGER_SHIFT`、`player_struct_size` 与位置字段需与上游 FM24 schema
//! 保持一致，由 `tests.rs` 校验。

/// fm.exe 模块相对偏移：指向人类主教练容器对象。
pub(crate) const MANAGER_ROOT: u64 = 0x6365118;
/// 容器对象内主教练指针数组起止偏移（数组只有 1 个元素：人类主教练对象）。
pub(crate) const MANAGER_VEC_BEGIN: u64 = 0x18;
pub(crate) const MANAGER_VEC_END: u64 = 0x20;
/// 人类主教练身份块相对主教练对象的位移。
pub(crate) const HUMAN_MANAGER_SHIFT: u64 = 0x358;
/// 俱乐部全名字段 `c_full_name` 的偏移。
pub(crate) const CLUB_NAME_OFFSET: u64 = 0xC0;
/// 俱乐部对象内自有球队指针数组起止偏移（一线队、青年队等）。
pub(crate) const TEAMS_BEGIN: u64 = 0x18;
pub(crate) const TEAMS_END: u64 = 0x20;
/// 俱乐部对象内关联球队指针数组起止偏移（二队/B 队等）。
pub(crate) const LINKED_TEAMS_BEGIN: u64 = 0x30;
pub(crate) const LINKED_TEAMS_END: u64 = 0x38;
/// 球队对象内球员指针数组起止偏移。
pub(crate) const PLAYERS_BEGIN: u64 = 0x38;
pub(crate) const PLAYERS_END: u64 = 0x40;
/// 普通球员（ACTUAL_PLAYER）vtable 相对 fm.exe 的偏移。
pub(crate) const PLAYER_VTABLE: u64 = 0x5A4E958;
/// 球员兼职员（ACTUAL_PLAYER_AND_NON_PLAYER）vtable 相对 fm.exe 的偏移。
pub(crate) const PLAYER_COACH_VTABLE: u64 = 0x5C7E798;
/// 虚拟球员（占位对象，无真实数据）vtable 相对 fm.exe 的偏移。
pub(crate) const VIRTUAL_PLAYER_VTABLE: u64 = 0x5C7D028;
/// 球员兼职员人员信息块相对普通球员的后移量；球员部分（CA/PA 等）不后移。
pub(crate) const PLAYER_COACH_SHIFT: u64 = 0xF0;
/// 读取单个球员结构体时的字节长度（pool stride）。
pub(crate) const PLAYER_STRUCT_SIZE: u64 = 0x3E8;
/// 球员部分不随人员信息块后移，以下偏移相对球员对象起点。
/// 球员能力值字段偏移。
pub(crate) const CA_OFFSET: u64 = 0x0200;
pub(crate) const PA_OFFSET: u64 = 0x0202;
/// 球员当前球队指针偏移；位于球员部分，不随人员信息块后移。
pub(crate) const PLAYER_TEAM_OFFSET: u64 = 0x0130;
/// 球队所属俱乐部指针偏移。
pub(crate) const TEAM_CLUB_OFFSET: u64 = 0x30;
/// 位置字段的显示缩写与熟悉度字节偏移，顺序取自 FM24 schema 的 Positions 分类。
pub(crate) const POSITIONS: [(&str, u64); 15] = [
    ("GK", 0x0208),
    ("SW", 0x0209),
    ("DL", 0x020A),
    ("DC", 0x020B),
    ("DR", 0x020C),
    ("DM", 0x020D),
    ("ML", 0x020E),
    ("MC", 0x020F),
    ("MR", 0x0210),
    ("AML", 0x0211),
    ("AMC", 0x0212),
    ("AMR", 0x0213),
    ("ST", 0x0214),
    ("WBL", 0x0215),
    ("WBR", 0x0216),
];

/// 球员能力值与位置熟悉度的连续读取区间（含起点，不含终点）。
pub(crate) const PLAYER_ATTRIBUTES_BEGIN: u64 = CA_OFFSET;
pub(crate) const PLAYER_ATTRIBUTES_END: u64 = POSITIONS[POSITIONS.len() - 1].1 + 1;

/// 人员信息块字段偏移；从按 shift 切出的人员信息块切片读取。
pub(crate) const DOB_OFFSET: u64 = 0x02BC;

/// fm.exe 内指向存档对象的静态指针偏移。
pub(crate) const SAVEGAME_OBJECT_RVA: u64 = 0x63659C0;
/// 存档对象内读档次数的偏移，每次读档加 1。
pub(crate) const SAVEGAME_LOADS_OFFSET: u64 = 0xA0;

#[cfg(test)]
mod tests;
