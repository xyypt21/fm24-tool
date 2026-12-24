//! 读档次数基线更新的测试。

use super::observe_save;

#[test]
fn first_save_mark_sets_baseline_without_change() {
    let mut last_save = None;
    assert_eq!(observe_save(&mut last_save, 3), None);
    assert_eq!(last_save, Some(3));
}

#[test]
fn unchanged_save_mark_does_not_report_change() {
    let mut last_save = Some(3);
    assert_eq!(observe_save(&mut last_save, 3), None);
    assert_eq!(last_save, Some(3));
}

#[test]
fn changed_save_mark_reports_previous_and_current() {
    let mut last_save = Some(3);
    assert_eq!(observe_save(&mut last_save, 5), Some((3, 5)));
    assert_eq!(last_save, Some(5));
}
