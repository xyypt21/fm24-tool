//! 球员模型与 CA 增长年龄限制的单元测试。

use super::*;

fn player(ca: u16, pa: u16, age: f64) -> Player {
    Player::new(0, 0, "测试球员".to_string(), ca, pa, age).unwrap()
}

#[test]
fn raise_ca_only_below_age_limit() {
    let mut young = player(100, 120, 23.9);
    assert_eq!(young.raise_ca(24, 1), Some(101));
    assert_eq!(young.ca, 101);

    let mut adult = player(100, 120, 24.0);
    assert_eq!(adult.raise_ca(24, 1), None);
    assert_eq!(adult.ca, 100);

    let mut custom = player(100, 120, 19.9);
    assert_eq!(custom.raise_ca(20, 1), Some(101));
    assert_eq!(custom.raise_ca(19, 1), None);
}

#[test]
fn raise_ca_uses_configured_gain_and_caps_at_pa() {
    let mut young = player(100, 120, 20.0);
    assert_eq!(young.raise_ca(24, 3), Some(103));
    assert_eq!(young.raise_ca(24, 5), Some(108));
    assert_eq!(young.raise_ca(24, 50), Some(120));
    assert_eq!(young.raise_ca(24, 1), None);

    let mut zero_gain = player(100, 120, 20.0);
    assert_eq!(zero_gain.raise_ca(24, 0), None);
    assert_eq!(zero_gain.ca, 100);
}

#[test]
fn raise_ca_stops_at_pa() {
    let mut player = player(120, 120, 18.0);
    assert_eq!(player.raise_ca(24, 1), None);
    assert_eq!(player.ca, 120);
}
