//! 进度变化判断的测试。

use time::{Date, Month};

use super::{Progress, calculate_ca_limit, check_progress, find_growable_players, next_ca};
use crate::game::Player;

fn date(year: i32, month: u8, day: u8) -> Date {
    Date::from_calendar_date(year, Month::try_from(month).unwrap(), day).unwrap()
}

#[test]
fn unchanged_when_save_and_month_are_same() {
    let previous = date(2026, 1, 31);
    let current = date(2026, 1, 1);
    assert_eq!(
        check_progress(3, 3, previous, current).unwrap(),
        Progress::Unchanged
    );
}

#[test]
fn reloaded_when_save_count_increases_by_one() {
    let previous = date(2026, 1, 31);
    let current = date(2026, 4, 1);
    assert_eq!(
        check_progress(3, 4, previous, current).unwrap(),
        Progress::Reloaded
    );
}

#[test]
fn rejects_other_save_count_changes() {
    let previous = date(2026, 1, 31);
    let current = date(2026, 2, 1);
    assert!(check_progress(3, 3, previous, current).is_ok());
    assert!(check_progress(3, 5, previous, current).is_err());
    assert!(check_progress(3, 2, previous, current).is_err());
}

#[test]
fn month_advanced_only_by_one() {
    let date = |year, month, day| {
        Date::from_calendar_date(year, Month::try_from(month).unwrap(), day).unwrap()
    };
    assert_eq!(
        check_progress(3, 3, date(2026, 1, 31), date(2026, 2, 1)).unwrap(),
        Progress::MonthAdvanced
    );
    assert_eq!(
        check_progress(3, 3, date(2026, 12, 31), date(2027, 1, 1)).unwrap(),
        Progress::MonthAdvanced
    );
    assert!(check_progress(3, 3, date(2026, 1, 1), date(2026, 3, 1)).is_err());
    assert!(check_progress(3, 3, date(2026, 12, 1), date(2026, 1, 1)).is_err());
    assert!(check_progress(3, 3, date(2026, 12, 1), date(2028, 1, 1)).is_err());
    assert!(check_progress(3, 3, date(2027, 1, 1), date(2026, 1, 1)).is_err());
    assert!(check_progress(3, 3, date(2026, 5, 1), date(2027, 6, 1)).is_err());
}

#[test]
fn ca_limit_depends_on_age() {
    assert_eq!(calculate_ca_limit(17.9, 50, 100), 70);
    assert_eq!(calculate_ca_limit(18.0, 50, 100), 80);
    assert_eq!(calculate_ca_limit(19.9, 50, 100), 80);
    assert_eq!(calculate_ca_limit(20.0, 50, 100), 90);
    assert_eq!(calculate_ca_limit(21.9, 50, 100), 90);
    assert_eq!(calculate_ca_limit(22.0, 50, 100), 100);
    assert_eq!(calculate_ca_limit(23.9, 50, 100), 100);
    assert_eq!(calculate_ca_limit(24.0, 50, 100), 50);
    assert_eq!(calculate_ca_limit(30.0, 150, 100), 150);
}

#[test]
fn ca_limit_truncates_percentages() {
    assert_eq!(calculate_ca_limit(20.0, 100, 199), 179);
    assert_eq!(calculate_ca_limit(20.0, 100, 198), 178);
    assert_eq!(calculate_ca_limit(18.0, 100, 199), 159);
    assert_eq!(calculate_ca_limit(17.9, 100, 199), 139);
}

#[test]
fn next_ca_respects_age_limit() {
    let player = |ca, pa, age| Player {
        addr: 0,
        name: "测试球员".to_string(),
        positions: Vec::new(),
        ca,
        pa,
        age,
    };
    assert_eq!(next_ca(&player(69, 100, 17.9)), Some(70));
    assert_eq!(next_ca(&player(70, 100, 17.9)), None);
    assert_eq!(next_ca(&player(79, 100, 18.0)), Some(80));
    assert_eq!(next_ca(&player(80, 100, 18.0)), None);
    assert_eq!(next_ca(&player(99, 100, 22.0)), Some(100));
    assert_eq!(next_ca(&player(100, 100, 22.0)), None);
    assert_eq!(next_ca(&player(50, 100, 24.0)), None);
    assert_eq!(next_ca(&player(150, 100, 30.0)), None);

    let players = vec![
        player(69, 100, 17.9),
        player(70, 100, 17.9),
        player(50, 100, 24.0),
        player(99, 100, 22.0),
    ];
    let growable = find_growable_players(&players);
    let summary: Vec<_> = growable
        .iter()
        .map(|player| (player.ca, player.pa, player.age))
        .collect();
    assert_eq!(summary, [(69, 100, 17.9), (99, 100, 22.0)]);
}
