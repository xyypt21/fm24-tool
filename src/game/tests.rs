//! 球员领域模型的测试。

use super::{Player, sort_players};

fn player(ca: u16, pa: u16, age: f64) -> Player {
    Player::new(0, "测试球员".to_string(), Vec::new(), ca, pa, age)
}

#[test]
fn ca_limit_depends_on_age() {
    assert_eq!(player(50, 100, 17.9).ca_limit, 70);
    assert_eq!(player(50, 100, 18.0).ca_limit, 80);
    assert_eq!(player(50, 100, 19.9).ca_limit, 80);
    assert_eq!(player(50, 100, 20.0).ca_limit, 90);
    assert_eq!(player(50, 100, 21.9).ca_limit, 90);
    assert_eq!(player(50, 100, 22.0).ca_limit, 100);
    assert_eq!(player(50, 100, 23.9).ca_limit, 100);
    assert_eq!(player(50, 100, 24.0).ca_limit, 50);
    assert_eq!(player(150, 100, 30.0).ca_limit, 150);
}

#[test]
fn ca_limit_truncates_percentages() {
    assert_eq!(player(100, 199, 20.0).ca_limit, 179);
    assert_eq!(player(100, 198, 20.0).ca_limit, 178);
    assert_eq!(player(100, 199, 18.0).ca_limit, 159);
    assert_eq!(player(100, 199, 17.9).ca_limit, 139);
}

#[test]
fn pa_expected_projects_monthly_growth_up_to_three_years() {
    assert_eq!(player(100, 200, 24.0).pa_expected, 100);
    assert_eq!(player(100, 200, 30.0).pa_expected, 100);
    assert_eq!(player(100, 200, 23.9).pa_expected, 101);
    assert_eq!(player(100, 200, 22.0).pa_expected, 124);
    assert_eq!(player(100, 200, 20.0).pa_expected, 136);
    assert_eq!(player(50, 200, 17.9).pa_expected, 86);
    assert_eq!(player(100, 100, 22.0).pa_expected, 100);
    assert_eq!(player(50, 60, 17.9).pa_expected, 60);
}

#[test]
fn ca_expected_raises_ca_by_at_most_one_year() {
    assert_eq!(player(100, 200, 24.0).ca_expected, 100);
    assert_eq!(player(100, 200, 30.0).ca_expected, 100);
    assert_eq!(player(100, 200, 23.9).ca_expected, 101);
    assert_eq!(player(100, 200, 22.0).ca_expected, 112);
    assert_eq!(player(50, 200, 17.9).ca_expected, 62);
    assert_eq!(player(100, 100, 22.0).ca_expected, 100);
}

#[test]
fn players_sort_by_expected_ca_then_expected_pa() {
    let mut players = vec![
        Player::new(0, "B".to_string(), Vec::new(), 90, 300, 18.0),
        Player::new(0, "A".to_string(), Vec::new(), 100, 200, 23.9),
        Player::new(0, "C".to_string(), Vec::new(), 90, 300, 18.0),
    ];
    sort_players(&mut players);
    let names: Vec<_> = players.iter().map(|player| player.name.as_str()).collect();
    assert_eq!(names, ["B", "C", "A"]);
}

#[test]
fn can_grow_ca_respects_age_limit() {
    assert!(player(69, 100, 17.9).can_grow_ca());
    assert!(!player(70, 100, 17.9).can_grow_ca());
    assert!(player(79, 100, 18.0).can_grow_ca());
    assert!(!player(80, 100, 18.0).can_grow_ca());
    assert!(player(99, 100, 22.0).can_grow_ca());
    assert!(!player(100, 100, 22.0).can_grow_ca());
    assert!(!player(50, 100, 24.0).can_grow_ca());
    assert!(!player(150, 100, 30.0).can_grow_ca());
}
