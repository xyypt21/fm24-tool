//! 阵容挑选的测试。

use super::{LineupDeficit, LineupPlayer, build_lineup, find_sell_players, lineup_deficits};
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
        players.push(player(name, ca, 200, 23.5, &["DC"]));
    }
    players.push(player("F", 70, 200, 17.0, &["DC"]));
    players.push(player("G", 80, 200, 23.5, &["DC"]));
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
fn deficits_use_lower_twenty_percent_threshold_and_sum_by_position() {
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
    let (threshold, summary): (u16, Vec<_>) = {
        let (threshold, deficits) = lineup_deficits(&lineup);
        let summary = deficits
            .into_iter()
            .map(|LineupDeficit { position, deficit }| (position, deficit))
            .collect::<Vec<_>>();
        (threshold, summary)
    };
    assert_eq!(threshold, 16);
    assert_eq!(summary, [("DC".to_string(), 18), ("DM".to_string(), 11)]);
}

#[test]
fn threshold_increment_includes_players_equal_to_cutoff() {
    let (threshold, deficits) = lineup_deficits(&[]);
    assert_eq!(threshold, 0);
    assert!(deficits.is_empty());
    let (threshold, deficits) = lineup_deficits(&[entry(1, "GK1", 100), entry(2, "GK2", 100)]);
    assert_eq!(threshold, 101);
    let summary: Vec<_> = deficits
        .into_iter()
        .map(|LineupDeficit { position, deficit }| (position, deficit))
        .collect();
    assert_eq!(summary, [("GK".to_string(), 2)]);
}

fn roster(addr: u64, name: &str, value: u16, age: f64) -> Player {
    Player::new(addr, name.to_string(), Vec::new(), value, value, age)
}

#[test]
fn sell_players_respect_age_lineup_and_threshold() {
    let mut loaned = roster(9, "外租老龄", 100, 30.0);
    loaned.loaned_out = true;
    let players = vec![
        roster(1, "老龄未入阵", 100, 24.0),
        roster(2, "老龄入阵", 100, 24.0),
        roster(3, "临界预期PA", 50, 23.0),
        roster(4, "低预期PA未入阵", 49, 23.0),
        roster(5, "低预期PA入阵", 49, 22.0),
        roster(6, "临界年龄低预期PA未入阵", 40, 22.0),
        roster(7, "临界年龄低预期PA入阵", 40, 22.0),
        roster(8, "年轻低预期PA", 10, 21.9),
        loaned,
    ];
    let lineup = vec![
        LineupPlayer {
            position: "GK1".to_string(),
            player: players[1].clone(),
        },
        LineupPlayer {
            position: "DC1".to_string(),
            player: players[4].clone(),
        },
        LineupPlayer {
            position: "DC2".to_string(),
            player: players[6].clone(),
        },
    ];
    let names: Vec<_> = find_sell_players(&players, &lineup, 50)
        .into_iter()
        .map(|player| player.name)
        .collect();
    assert_eq!(names, ["低预期PA未入阵", "临界年龄低预期PA未入阵"]);
}

#[test]
fn loaned_out_players_are_filtered_out_of_lineup_deficits_and_sell_players() {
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
    let (threshold, deficits) = lineup_deficits(&lineup);
    assert_eq!(threshold, 201);
    let summary: Vec<_> = deficits
        .into_iter()
        .map(|LineupDeficit { position, deficit }| (position, deficit))
        .collect();
    assert_eq!(summary, [("ST".to_string(), 1)]);
    assert!(find_sell_players(&players, &lineup, threshold).is_empty());
}
