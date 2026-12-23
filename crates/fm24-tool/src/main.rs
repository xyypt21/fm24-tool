//! FM24 工具程序入口。

use anyhow::Result;

fn main() -> Result<()> {
    let name = fm24_game::read_controlled_club_name()?;
    println!("{name}");
    Ok(())
}
