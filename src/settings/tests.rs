//! 用户设置校验、球队位置解析与 CA 阈值计算的单元测试。

use super::*;

#[test]
fn default_settings_are_valid() {
    let settings = Settings::default();
    assert!(settings.is_valid());
    let parsed = parse_team_positions(&settings.team_positions).unwrap();
    let total: u16 = parsed.iter().map(|(_, count)| u16::from(*count)).sum();
    assert_eq!(total, 11);
}

#[test]
fn accepts_ordered_age_thresholds() {
    let settings = Settings {
        max_age: 30,
        age_young: 16,
        age_mid: 18,
        age_old: 20,
        ca_gain: 5,
        ..Settings::default()
    };
    assert!(settings.is_valid());
}

#[test]
fn parses_team_positions_with_spaces_and_lowercase() {
    let parsed = parse_team_positions(" 2dc , 1gk, 1dl, 1dr, 2dm, 1aml, 1amc, 1amr, 1st ").unwrap();
    assert_eq!(parsed.len(), 9);
    assert_eq!(parsed[0], ("DC".to_string(), 2));
    assert_eq!(parsed[1], ("GK".to_string(), 1));
    let total: u16 = parsed.iter().map(|(_, count)| u16::from(*count)).sum();
    assert_eq!(total, 11);
}

#[test]
fn rejects_invalid_team_positions() {
    let invalid = [
        "10ST",
        "1GK,1DL,2DC,1DR,2DM,1AML,1AMC,1AMR",
        "1GK,10XX",
        "1GK,1GK,9ST",
        "0GK,11ST",
        "GK,10ST",
        "1GK,9ST,",
        "1GK,1DL,2DC,1DR,2DM,1AML,1AMC,1AMR,1ST,1ST",
    ];
    for value in invalid {
        assert!(parse_team_positions(value).is_err(), "应拒绝：{value}");
        assert!(
            !Settings {
                team_positions: value.to_string(),
                ..Settings::default()
            }
            .is_valid(),
            "设置校验应拒绝：{value}"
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
