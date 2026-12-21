//! FM24 工具核心领域：球员模型、设置读写、位置字段与位置表。

mod lineup;
mod model;
mod positions;
mod settings;

pub use lineup::build_position_table;
pub use model::{
    PLAYER_TABLE_HEADERS, PLAYER_TABLE_NAME, POSITION_TABLE_HEADERS, POSITION_TABLE_NAME, Player,
    PositionTableRow, Settings, Snapshot, Table, current_settings, sort_players,
};
pub use positions::POSITION_FIELDS;
pub use settings::{read_settings, reload_settings, write_settings};
