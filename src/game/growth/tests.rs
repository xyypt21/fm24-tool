//! 进度变化判断的测试。

use time::{Date, Month};

use super::{Progress, check_progress, retain_ca_growable_players};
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
fn growable_players_respect_age_limit() {
    let player = |ca, pa, age| Player::new(0, "测试球员".to_string(), Vec::new(), ca, pa, age);
    let retained = |ca, pa, age| {
        let mut players = vec![player(ca, pa, age)];
        retain_ca_growable_players(&mut players);
        !players.is_empty()
    };
    assert!(retained(69, 100, 17.9));
    assert!(!retained(70, 100, 17.9));
    assert!(retained(79, 100, 18.0));
    assert!(!retained(80, 100, 18.0));
    assert!(retained(99, 100, 22.0));
    assert!(!retained(100, 100, 22.0));
    assert!(!retained(50, 100, 24.0));
    assert!(!retained(150, 100, 30.0));

    let mut players = vec![
        player(69, 100, 17.9),
        player(70, 100, 17.9),
        player(50, 100, 24.0),
        player(99, 100, 22.0),
    ];
    retain_ca_growable_players(&mut players);
    let summary: Vec<_> = players
        .iter()
        .map(|player| (player.ca, player.pa, player.age))
        .collect();
    assert_eq!(summary, [(69, 100, 17.9), (99, 100, 22.0)]);
}
