//! FM24 工具核心领域：球员模型、设置与位置表。

mod player;

pub(crate) use player::{POSITION_FIELDS, Player, sort_players};
