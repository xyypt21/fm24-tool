//! 用户设置校验与球队位置处理的单元测试。

use crate::model::Settings;

use super::*;

fn positions_with(overrides: &[(&str, u8)]) -> BTreeMap<String, u8> {
    let mut positions = Settings::default().team_positions;
    for (position, count) in overrides {
        positions.insert((*position).to_string(), *count);
    }
    positions
}

#[test]
fn default_settings_are_valid() {
    let settings = Settings::default();
    assert!(settings.is_valid());
    assert_eq!(settings.team_positions.len(), 15);
    assert_eq!(settings.team_positions.get("GK"), Some(&1));
    assert_eq!(settings.team_positions.get("SW"), Some(&0));
    assert_eq!(settings.team_positions.get("DC"), Some(&2));
    let total: u16 = settings
        .team_positions
        .values()
        .map(|&count| u16::from(count))
        .sum();
    assert_eq!(total, 11);
}

#[test]
fn accepts_editable_team_positions_including_zero() {
    let settings = Settings {
        max_age: 30,
        age_young: 16,
        age_mid: 18,
        age_old: 20,
        ca_gain: 5,
        team_positions: positions_with(&[("GK", 0), ("SW", 1), ("ST", 0), ("DL", 2)]),
    };
    assert_eq!(settings.team_positions.get("GK"), Some(&0));
    assert!(settings.is_valid());
}

#[test]
fn serializes_team_positions_as_position_map() {
    let text = toml::to_string(&Settings::default()).unwrap();
    let value: toml::Value = toml::from_str(&text).unwrap();
    assert_eq!(value["max_age"].as_integer(), Some(24));
    assert_eq!(value["age_young"].as_integer(), Some(18));
    assert_eq!(value["age_mid"].as_integer(), Some(20));
    assert_eq!(value["age_old"].as_integer(), Some(22));
    assert_eq!(value["ca_gain"].as_integer(), Some(1));
    assert_eq!(value["team_positions"]["GK"].as_integer(), Some(1));
    assert_eq!(value["team_positions"]["SW"].as_integer(), Some(0));
    let decoded: Settings = toml::from_str(&text).unwrap();
    assert_eq!(decoded.team_positions.get("DC"), Some(&2));
}

#[test]
fn rejects_incomplete_settings() {
    assert!(toml::from_str::<Settings>("max_age = 30").is_err());
}

#[test]
fn rejects_invalid_team_positions() {
    let invalid = [
        positions_with(&[("GK", 2)]),              // 总数 12
        positions_with(&[("ST", 0)]),              // 总数 10
        positions_with(&[("XX", 1)]),              // 未知位置
        positions_with(&[("GK", 255), ("ST", 0)]), // 总数超过 11
        BTreeMap::new(),                           // 总数 0
    ];
    for positions in invalid {
        assert!(validate_team_positions(&positions).is_err());
        assert!(
            !Settings {
                team_positions: positions,
                ..Settings::default()
            }
            .is_valid()
        );
    }
}

#[test]
fn rejects_invalid_settings() {
    let gains = [
        Settings {
            ca_gain: 0,
            ..Settings::default()
        },
        Settings {
            ca_gain: 201,
            ..Settings::default()
        },
    ];
    for settings in gains {
        assert!(!settings.is_valid());
    }

    let ages = [
        Settings {
            age_young: 9,
            ..Settings::default()
        },
        Settings {
            age_old: 61,
            ..Settings::default()
        },
        Settings {
            age_young: 21,
            ..Settings::default()
        },
        Settings {
            age_mid: 23,
            ..Settings::default()
        },
        Settings {
            age_old: 25,
            ..Settings::default()
        },
    ];
    for settings in ages {
        assert!(!settings.is_valid());
    }
}
