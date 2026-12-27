//! 阵容挑选的测试。

use super::{
    LineupPlayer, PositionDifference, build_lineup, find_sell_players, position_differences,
};
use crate::game::Player;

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

fn slots(players: &[Player]) -> Vec<(String, String)> {
    build_lineup(players)
        .into_iter()
        .map(|LineupPlayer { position, player }| (position, player.name))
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
    let mut expected = Vec::new();
    for (position, count) in [
        ("GK", 2),
        ("DL", 4),
        ("DC", 6),
        ("DR", 4),
        ("DM", 6),
        ("AML", 4),
        ("AMC", 4),
        ("AMR", 4),
        ("ST", 4),
    ] {
        for index in 1..=count {
            expected.push(format!("{position}{index}"));
        }
    }
    let actual: Vec<_> = build_lineup(&players)
        .into_iter()
        .map(|entry| entry.position)
        .collect();
    assert_eq!(actual, expected);
}

#[test]
fn lineup_picks_expected_ca_then_expected_pa() {
    let mut players = Vec::new();
    for (name, ca) in [("A", 90), ("B", 89), ("C", 88), ("D", 87), ("E", 86)] {
        players.push(player(name, ca, 200, 22.5, &["DC"]));
    }
    players.push(player("F", 70, 200, 17.0, &["DC"]));
    players.push(player("G", 80, 200, 22.5, &["DC"]));
    let dc: Vec<_> = slots(&players)
        .into_iter()
        .filter(|(position, _)| position.starts_with("DC"))
        .collect();
    assert_eq!(
        dc,
        [
            ("DC1".to_string(), "A".to_string()),
            ("DC2".to_string(), "B".to_string()),
            ("DC3".to_string(), "C".to_string()),
            ("DC4".to_string(), "D".to_string()),
            ("DC5".to_string(), "F".to_string()),
            ("DC6".to_string(), "E".to_string()),
        ]
    );
}

#[test]
fn same_player_can_appear_in_multiple_positions() {
    let players = vec![
        player("多面手", 100, 200, 24.0, &["DC", "DM"]),
        player("仅后腰", 90, 200, 24.0, &["DM"]),
    ];
    let result = slots(&players);
    let dc: Vec<_> = result
        .iter()
        .filter(|(position, _)| position.starts_with("DC"))
        .cloned()
        .collect();
    let dm: Vec<_> = result
        .iter()
        .filter(|(position, _)| position.starts_with("DM"))
        .cloned()
        .collect();
    assert_eq!(dc, [("DC1".to_string(), "多面手".to_string())]);
    assert_eq!(
        dm,
        [
            ("DM1".to_string(), "多面手".to_string()),
            ("DM2".to_string(), "仅后腰".to_string()),
        ]
    );
}

#[test]
fn empty_positions_remain_empty() {
    assert!(build_lineup(&[]).is_empty());
}

fn entry(addr: u64, position: &str, expected_pa: u16) -> LineupPlayer {
    let player = Player::new(
        addr,
        format!("球员{addr}"),
        Vec::new(),
        expected_pa,
        expected_pa,
        24.0,
    );
    LineupPlayer {
        position: position.to_string(),
        player,
    }
}

#[test]
fn position_differences_use_deduplicated_overall_average_and_sort_ascending() {
    let lineup = vec![
        entry(1, "DC1", 5),
        entry(2, "DC2", 10),
        entry(3, "DC3", 15),
        entry(4, "DC4", 20),
        entry(5, "DC5", 25),
        entry(6, "DC6", 30),
        entry(7, "DL1", 35),
        entry(8, "DL2", 40),
        entry(9, "DL3", 45),
        entry(10, "DL4", 50),
        entry(11, "DM1", 55),
        entry(12, "DM2", 60),
        entry(13, "GK1", 65),
        entry(14, "GK2", 70),
        entry(15, "ST1", 75),
        entry(1, "DM3", 5),
    ];
    let summary: Vec<(String, f64, f64)> = position_differences(&lineup)
        .into_iter()
        .map(
            |PositionDifference {
                 position,
                 average_pa_expected,
                 difference,
             }| (position, average_pa_expected, difference),
        )
        .collect();
    assert_eq!(
        summary,
        [
            ("DC".to_string(), 17.5, -22.5),
            ("DM".to_string(), 40.0, 0.0),
            ("DL".to_string(), 42.5, 2.5),
            ("GK".to_string(), 67.5, 27.5),
            ("ST".to_string(), 75.0, 35.0),
        ]
    );
}

#[test]
fn empty_positions_are_omitted_from_position_differences() {
    assert!(position_differences(&[]).is_empty());
    let differences = position_differences(&[entry(1, "GK1", 100), entry(2, "GK2", 101)]);
    assert_eq!(differences.len(), 1);
    assert_eq!(differences[0].position, "GK");
    assert_eq!(differences[0].average_pa_expected, 100.5);
    assert_eq!(differences[0].difference, 0.0);
}

fn roster(addr: u64, name: &str, value: u16, age: f64) -> Player {
    Player::new(addr, name.to_string(), Vec::new(), value, value, age)
}

#[test]
fn sell_players_require_age_and_expected_pa_below_lineup_minimum() {
    let mut loaned = roster(9, "外租低预期PA", 10, 30.0);
    loaned.loaned_out = true;
    let players = vec![
        roster(1, "等于阵容最低预期PA", 50, 24.0),
        roster(2, "低于阵容最低预期PA", 49, 23.0),
        roster(3, "临界年龄低于最低预期PA", 49, 21.0),
        roster(4, "年轻低于最低预期PA", 10, 20.9),
        roster(5, "入阵球员", 100, 24.0),
        loaned,
    ];
    let lineup = vec![
        LineupPlayer {
            position: "GK1".to_string(),
            player: roster(6, "阵容高预期PA", 100, 24.0),
        },
        LineupPlayer {
            position: "DC1".to_string(),
            player: roster(7, "阵容最低预期PA", 50, 24.0),
        },
    ];
    let names: Vec<_> = find_sell_players(&players, &lineup)
        .into_iter()
        .map(|player| player.name)
        .collect();
    assert_eq!(names, ["低于阵容最低预期PA", "临界年龄低于最低预期PA"]);
    assert!(find_sell_players(&players, &[]).is_empty());
}

#[test]
fn loaned_out_players_are_filtered_out_of_position_differences_and_sell_players() {
    let active = player("在队", 200, 200, 24.0, &["ST"]);
    let mut loaned = player("外租", 50, 50, 30.0, &["ST"]);
    loaned.loaned_out = true;
    let players = vec![active.clone(), loaned.clone()];
    assert_eq!(slots(&players), [("ST1".to_string(), "在队".to_string())]);

    let lineup = vec![
        LineupPlayer {
            position: "ST1".to_string(),
            player: active,
        },
        LineupPlayer {
            position: "ST2".to_string(),
            player: loaned,
        },
    ];
    let differences = position_differences(&lineup);
    assert_eq!(differences.len(), 1);
    assert_eq!(differences[0].position, "ST");
    assert_eq!(differences[0].average_pa_expected, 200.0);
    assert_eq!(differences[0].difference, 0.0);
    assert!(find_sell_players(&players, &lineup).is_empty());
}
