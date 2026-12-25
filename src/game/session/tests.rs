//! 会话构建校验的测试。

use crate::game::Player;
use crate::game_version::GameBuild;

use super::{LineupColumn, build_lineup, validate_build};

fn player(name: &str, ca: u16, pa: u16, age: f64, positions: &[&str]) -> Player {
    Player::new(
        0,
        name.to_string(),
        positions
            .iter()
            .map(|position| position.to_string())
            .collect(),
        ca,
        pa,
        age,
    )
}

fn columns(players: &[Player]) -> Vec<(String, Vec<String>)> {
    build_lineup(players)
        .into_iter()
        .map(|LineupColumn { position, players }| (position, players))
        .collect()
}

#[test]
fn lineup_has_expected_positions_and_slot_counts() {
    let positions = ["GK", "DL", "DC", "DR", "DM", "AML", "AMC", "AMR", "ST"];
    let players: Vec<Player> = (0..8)
        .map(|index| {
            player(
                &format!("球员{index}"),
                100 - index as u16,
                200,
                24.0,
                &positions,
            )
        })
        .collect();
    let result = build_lineup(&players);
    let summary: Vec<_> = result
        .iter()
        .map(|column| (column.position.as_str(), column.players.len()))
        .collect();
    assert_eq!(
        summary,
        [
            ("GK", 2),
            ("DL", 4),
            ("DC", 6),
            ("DR", 4),
            ("DM", 6),
            ("AML", 4),
            ("AMC", 4),
            ("AMR", 4),
            ("ST", 4),
        ]
    );
}

#[test]
fn lineup_picks_expected_ca_then_expected_pa() {
    let mut players = Vec::new();
    for (name, ca) in [("A", 90), ("B", 89), ("C", 88), ("D", 87), ("E", 86)] {
        players.push(player(name, ca, 200, 23.5, &["DC"]));
    }
    players.push(player("F", 70, 200, 17.0, &["DC"]));
    players.push(player("G", 80, 200, 23.5, &["DC"]));
    let result = columns(&players);
    let dc = result
        .iter()
        .find(|(position, _)| position == "DC")
        .expect("存在 DC 列");
    assert_eq!(dc.1, ["A", "B", "C", "D", "E", "F"]);
}

#[test]
fn same_player_can_appear_in_multiple_positions() {
    let players = vec![
        player("多面手", 100, 200, 24.0, &["DC", "DM"]),
        player("仅后腰", 90, 200, 24.0, &["DM"]),
    ];
    let result = columns(&players);
    let dc = result
        .iter()
        .find(|(position, _)| position == "DC")
        .expect("存在 DC 列");
    let dm = result
        .iter()
        .find(|(position, _)| position == "DM")
        .expect("存在 DM 列");
    assert_eq!(dc.1, ["多面手"]);
    assert_eq!(dm.1, ["多面手", "仅后腰"]);
}

#[test]
fn empty_positions_remain_empty() {
    let result = columns(&[]);
    assert!(result.iter().all(|(_, players)| players.is_empty()));
}

#[test]
fn accepts_recorded_fm24_epic_build() {
    assert!(validate_build(GameBuild::FM24_EPIC).is_ok());
}

#[test]
fn rejects_other_releases_and_fm24_steam() {
    assert!(validate_build(GameBuild::FM26_STEAM).is_err());
    assert!(validate_build(GameBuild::FM27_STEAM).is_err());
    assert!(validate_build(GameBuild::FM24_STEAM).is_err());
}

#[test]
fn rejects_unpinned_or_altered_fm24_builds() {
    let detected = GameBuild::detected(
        GameBuild::FM24_EPIC.recorded,
        GameBuild::FM24_EPIC.storefront(),
    );
    assert!(validate_build(detected).is_err());

    let mut altered = GameBuild::FM24_EPIC;
    altered.addresses.rva_current_date ^= 1;
    assert!(validate_build(altered).is_err());
}
