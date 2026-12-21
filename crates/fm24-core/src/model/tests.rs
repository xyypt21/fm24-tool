//! 球员模型与 CA 增长年龄阈值的单元测试。

use super::*;

fn player_with(ca: u16, pa: u16, age: f64, settings: &Settings) -> Player {
    let (expected_ca, limit_ca, expected_pa, new_ca) =
        calculate_derived_values(age, ca, pa, settings);
    Player {
        addr: 0,
        name: "测试球员".to_string(),
        positions: vec!["ST".to_string()],
        ca,
        pa,
        expected_ca,
        limit_ca,
        expected_pa,
        new_ca,
        age,
    }
}

fn player(ca: u16, pa: u16, age: f64) -> Player {
    player_with(ca, pa, age, &Settings::default())
}

#[test]
fn limit_ca_follows_age_bands() {
    let cases = [
        (17.9, 95),  // 70% of 137 = 95.9，向下截断
        (18.0, 109), // 80% of 137 = 109.6
        (19.9, 109),
        (20.0, 123), // 90% of 137 = 123.3
        (21.9, 123),
        (22.0, 137),
        (23.9, 137),
        (24.0, 100), // 年龄上限及以上：阈值为当前 CA
    ];
    for (age, limit) in cases {
        let current = player(100, 137, age);
        assert_eq!(current.limit_ca, limit, "年龄 {age} 的阈值应为 {limit}");
    }
}

#[test]
fn new_ca_and_write_cap_at_age_threshold() {
    let gain5 = Settings {
        ca_gain: 5,
        ..Settings::default()
    };
    let zero_gain = Settings {
        ca_gain: 0,
        ..Settings::default()
    };

    let mut youngest = player_with(90, 137, 17.0, &gain5);
    assert_eq!(youngest.limit_ca, 95);
    assert_eq!(youngest.new_ca, Some(95));
    assert_eq!(youngest.ca, 90);
    assert_eq!(youngest.apply_raise(&gain5), Some(95));
    assert_eq!(youngest.ca, 95);
    assert_eq!(youngest.new_ca, None);
    assert_eq!(youngest.apply_raise(&gain5), None);

    let mut young = player_with(104, 137, 18.0, &gain5);
    assert_eq!(young.limit_ca, 109);
    assert_eq!(young.new_ca, Some(109));
    assert_eq!(young.apply_raise(&gain5), Some(109));
    assert_eq!(young.apply_raise(&gain5), None);

    let mut older = player_with(118, 137, 21.9, &gain5);
    assert_eq!(older.limit_ca, 123);
    assert_eq!(older.new_ca, Some(123));
    assert_eq!(older.apply_raise(&gain5), Some(123));
    assert_eq!(older.apply_raise(&gain5), None);

    let mut adult = player_with(132, 137, 22.0, &gain5);
    assert_eq!(adult.limit_ca, 137);
    assert_eq!(adult.new_ca, Some(137));
    assert_eq!(adult.apply_raise(&gain5), Some(137));
    assert_eq!(adult.apply_raise(&gain5), None);

    // 完整增量会越过阈值时不能提升，不做截断。
    let partial = player_with(94, 137, 17.0, &gain5);
    assert_eq!(partial.new_ca, None);
    let partial_default = player(94, 137, 17.0);
    assert_eq!(partial_default.new_ca, Some(95));

    let mut zero = player_with(100, 137, 20.0, &zero_gain);
    assert_eq!(zero.new_ca, None);
    assert_eq!(zero.apply_raise(&zero_gain), None);
    assert_eq!(zero.ca, 100);
}

#[test]
fn expected_ca_projects_growth_up_to_one_year() {
    let settings = Settings::default();
    let cases = [
        (24.0, 100, 100), // 达到年龄上限：预期 CA 为当前 CA
        (25.5, 100, 100),
        (23.5, 100, 106), // 剩余 0.5 年：100 + 0.5 * 12 * 1
        (23.9, 100, 101), // 向下取整
        (23.0, 100, 112), // 剩余 1 年：100 + 1 * 12 * 1
        (17.0, 100, 112), // 年龄差最多按 1 年
    ];
    for (age, ca, expected) in cases {
        let current = player_with(ca, 200, age, &settings);
        assert_eq!(
            current.expected_ca, expected,
            "年龄 {age} 的预期 CA 应为 {expected}"
        );
    }

    let faster = Settings {
        ca_gain: 3,
        ..Settings::default()
    };
    let current = player_with(100, 200, 23.5, &faster);
    assert_eq!(current.expected_ca, 118);
}

#[test]
fn expected_pa_projects_growth_up_to_three_years_and_pa() {
    let settings = Settings::default();
    let cases = [
        (24.0, 100, 150, 100), // 达到年龄上限：预期 PA 为当前 CA
        (25.5, 100, 150, 100),
        (23.0, 100, 150, 112), // 剩余 1 年：100 + 1 * 12 * 1
        (17.0, 100, 200, 136), // 剩余年数最多按 3 年：100 + 3 * 12 * 1
        (17.0, 100, 120, 120), // 不超过 PA
    ];
    for (age, ca, pa, expected) in cases {
        let current = player_with(ca, pa, age, &settings);
        assert_eq!(
            current.expected_pa, expected,
            "年龄 {age} 的预期 PA 应为 {expected}"
        );
    }
}

#[test]
fn raising_ca_updates_expected_values() {
    let mut young = player(100, 150, 20.0);
    assert_eq!(young.expected_ca, 112);
    assert_eq!(young.expected_pa, 136);
    assert_eq!(young.new_ca, Some(101));
    assert_eq!(young.apply_raise(&Settings::default()), Some(101));
    assert_eq!(young.ca, 101);
    assert_eq!(young.expected_ca, 113);
    assert_eq!(young.expected_pa, 137);
    assert_eq!(young.new_ca, Some(102));
}

#[test]
fn write_stops_at_max_age() {
    let mut veteran = player(100, 150, 24.0);
    assert_eq!(veteran.limit_ca, 100);
    assert_eq!(veteran.new_ca, None);
    assert_eq!(veteran.apply_raise(&Settings::default()), None);
    assert_eq!(veteran.ca, 100);
}

#[test]
fn table_contains_name_headers_and_rows() {
    let table = Table::new(
        PLAYER_TABLE_NAME,
        &PLAYER_TABLE_HEADERS,
        vec![player(100, 150, 20.0)],
    );
    assert_eq!(table.name, "可提升球员");
    let headers: Vec<&str> = table.headers.iter().map(String::as_str).collect();
    assert_eq!(
        headers,
        vec![
            "姓名", "位置", "年龄", "CA", "预期CA", "阈值", "PA", "预期PA"
        ]
    );
    assert_eq!(table.rows.len(), 1);
    assert_eq!(table.rows[0].ca, 100);
    assert_eq!(table.rows[0].pa, 150);
}

#[test]
fn custom_age_thresholds_are_used() {
    let settings = Settings {
        max_age: 20,
        age_young: 15,
        age_mid: 17,
        age_old: 19,
        ca_gain: 3,
        ..Settings::default()
    };
    let cases = [
        (14.9, 105), // 70% of 150
        (15.0, 120), // 80% of 150
        (17.0, 135), // 90% of 150
        (19.0, 150), // 100% of 150
        (20.0, 104), // 年龄上限及以上：阈值为当前 CA
    ];
    for (age, limit) in cases {
        let current = player_with(104, 150, age, &settings);
        assert_eq!(current.limit_ca, limit, "年龄 {age} 的阈值应为 {limit}");
    }

    let mut youngest = player_with(102, 150, 14.9, &settings);
    assert_eq!(youngest.new_ca, Some(105));
    assert_eq!(youngest.apply_raise(&settings), Some(105));
    assert_eq!(youngest.apply_raise(&settings), None);
}
