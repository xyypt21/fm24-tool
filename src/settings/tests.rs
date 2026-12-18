//! 设置校验的单元测试。

use super::*;

#[test]
fn save_max_age_rejects_out_of_range() {
    assert!(save_max_age(MIN_MAX_AGE - 1).is_err());
    assert!(save_max_age(MAX_MAX_AGE + 1).is_err());
}
