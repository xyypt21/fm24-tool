//! FM24 工具核心领域：俱乐部、球员模型、设置与位置表。

mod club;
mod player;

pub(crate) use club::Club;
pub(crate) use player::{POSITION_FIELDS, Player, sort_players};
