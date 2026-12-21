//! 球队位置设置筛选的单元测试。

use std::collections::BTreeMap;

use crate::model::calculate_derived_values;
use crate::settings::Settings;

use super::*;

fn player(name: &str, positions: &str, ca: u16, pa: u16, age: f64) -> Player {
    let positions = positions.split('/').map(str::to_string).collect();
    let (expected_ca, limit_ca, expected_pa, new_ca) =
        calculate_derived_values(age, ca, pa, &Settings::default());
    Player {
        addr: 0,
        name: name.to_string(),
        positions,
        ca,
        pa,
        expected_ca,
        limit_ca,
        expected_pa,
        new_ca,
        age,
    }
}

fn formation(counts: &[(&str, u8)]) -> BTreeMap<String, u8> {
    counts
        .iter()
        .map(|&(position, count)| (position.to_string(), count))
        .collect()
}

#[test]
fn default_position_table_has_expected_order_and_slots() {
    let table = build_position_table(&[], &Settings::default().team_positions);
    let summary: Vec<(&str, usize)> = table
        .iter()
        .map(|row| (row.position.as_str(), row.slots))
        .collect();
    assert_eq!(
        summary,
        vec![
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
    assert!(table.iter().all(|row| row.position != "SW"));
    assert!(table.iter().all(|row| row.name.is_empty()));
}

#[test]
fn goalkeeper_always_has_two_slots() {
    let settings = Settings {
        team_positions: formation(&[("GK", 2), ("ST", 9)]),
        ..Settings::default()
    };
    let table = build_position_table(&[], &settings.team_positions);
    assert_eq!(table.len(), 2);
    assert_eq!(table[0].position, "GK");
    assert_eq!(table[0].slots, 2);
    assert_eq!(table[1].position, "ST");
    assert_eq!(table[1].slots, 20);
}

#[test]
fn goalkeeper_picks_by_expected_ca_then_highest_expected_pa() {
    let players = vec![
        player("GK潜质", "GK", 100, 150, 23.0), // 预期 CA 112，预期 PA 136
        player("GK稳定", "GK", 100, 120, 23.0), // 预期 CA 112，预期 PA 120
        player("GK年轻", "GK", 90, 150, 20.0),  // 预期 CA 102，预期 PA 126
        player("GK老将", "GK", 110, 150, 24.0), // 预期 CA 110，预期 PA 110
        player("ST天才", "ST", 140, 200, 15.0), // 不能被选入门将位置
    ];
    let table = build_position_table(&players, &Settings::default().team_positions);
    let gk_rows: Vec<&PositionTableRow> = table.iter().filter(|row| row.position == "GK").collect();
    let names: Vec<&str> = gk_rows.iter().map(|row| row.name.as_str()).collect();
    assert_eq!(names, vec!["GK潜质", "GK年轻"]);
    assert_eq!(gk_rows[0].age, 23.0);
    assert_eq!(gk_rows[0].expected_ca, 112);
    assert_eq!(gk_rows[0].expected_pa, 112);
}

#[test]
fn player_can_appear_in_multiple_positions() {
    let players = vec![player("多面手", "DC/DM", 120, 150, 24.0)];
    let table = build_position_table(&players, &Settings::default().team_positions);
    let dc: Vec<&PositionTableRow> = table.iter().filter(|row| row.position == "DC").collect();
    let dm: Vec<&PositionTableRow> = table.iter().filter(|row| row.position == "DM").collect();
    assert_eq!(dc.len(), 1);
    assert_eq!(dc[0].name, "多面手");
    assert_eq!(dc[0].age, 24.0);
    assert_eq!(dm.len(), 1);
    assert_eq!(dm[0].name, "多面手");
}
