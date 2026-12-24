//! 会话构建校验的测试。

use crate::game_version::GameBuild;

use super::validate_build;

#[test]
fn accepts_recorded_fm24_builds() {
    assert!(validate_build(GameBuild::FM24_STEAM).is_ok());
    assert!(validate_build(GameBuild::FM24_EPIC).is_ok());
}

#[test]
fn rejects_other_releases() {
    assert!(validate_build(GameBuild::FM26_STEAM).is_err());
    assert!(validate_build(GameBuild::FM27_STEAM).is_err());
}

#[test]
fn rejects_unpinned_or_altered_fm24_builds() {
    let detected = GameBuild::detected(
        GameBuild::FM24_STEAM.recorded,
        GameBuild::FM24_STEAM.storefront(),
    );
    assert!(validate_build(detected).is_err());

    let mut altered = GameBuild::FM24_STEAM;
    altered.addresses.rva_current_date ^= 1;
    assert!(validate_build(altered).is_err());
}
