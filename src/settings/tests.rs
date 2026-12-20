//! 用户设置校验、球队位置解析与旧格式兼容的单元测试。

use super::*;

fn positions_with(overrides: &[(&str, u8)]) -> BTreeMap<String, u8> {
    let mut positions = build_default_team_positions();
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
fn migrates_legacy_team_positions_string() {
    let text = r#"{"team_positions":"1GK,1DL,2DC,1DR,2DM,1AML,1AMC,1AMR,1ST"}"#;
    let settings: Settings = serde_json::from_str(text).unwrap();
    assert_eq!(settings.team_positions.get("GK"), Some(&1));
    assert_eq!(settings.team_positions.get("DC"), Some(&2));
    assert_eq!(settings.team_positions.get("SW"), Some(&0));
    assert_eq!(settings.team_positions.len(), 15);
    assert!(settings.is_valid());

    let parsed =
        parse_legacy_team_positions(" 2dc , 1gk, 1dl, 1dr, 2dm, 1aml, 1amc, 1amr, 1st ").unwrap();
    assert_eq!(parsed.get("DC"), Some(&2));
    assert_eq!(parsed.get("WBL"), Some(&0));
}

#[test]
fn serializes_team_positions_as_position_map() {
    let json = serde_json::to_value(Settings::default()).unwrap();
    assert_eq!(json["max_age"], 24);
    assert_eq!(json["age_young"], 18);
    assert_eq!(json["age_mid"], 20);
    assert_eq!(json["age_old"], 22);
    assert_eq!(json["ca_gain"], 1);
    assert_eq!(json["team_positions"]["GK"], 1);
    assert_eq!(json["team_positions"]["SW"], 0);
    let decoded: Settings = serde_json::from_value(json).unwrap();
    assert_eq!(decoded.team_positions.get("DC"), Some(&2));
}

#[test]
fn legacy_minimal_settings_serialize_with_all_fields() {
    let decoded: Settings = serde_json::from_str(r#"{"max_age": 30}"#).unwrap();
    let json = serde_json::to_value(&decoded).unwrap();
    assert_eq!(json["max_age"], 30);
    assert_eq!(json["age_young"], 18);
    assert_eq!(json["age_mid"], 20);
    assert_eq!(json["age_old"], 22);
    assert_eq!(json["ca_gain"], 1);
    assert_eq!(json["team_positions"].as_object().unwrap().len(), 15);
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
