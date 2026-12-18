//! 用户设置校验与 CA 阈值计算的单元测试。

use super::*;

#[test]
fn default_settings_are_valid() {
    let settings = Settings::default();
    assert!(settings.is_valid());
}

#[test]
fn accepts_ordered_age_thresholds() {
    let settings = Settings {
        max_age: 30,
        age_young: 16,
        age_mid: 18,
        age_old: 20,
        ca_gain: 5,
    };
    assert!(settings.is_valid());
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
