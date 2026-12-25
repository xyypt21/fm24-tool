//! 校验偏移常量与上游 FM24 schema 一致。

use crate::fields::fm24::FM24;
use crate::fields::{Category, Entity};

use super::{
    CA_OFFSET, CLUB_NAME_OFFSET, DOB_OFFSET, HUMAN_MANAGER_SHIFT, PA_OFFSET,
    PLAYER_ATTRIBUTES_BEGIN, PLAYER_ATTRIBUTES_END, PLAYER_COACH_SHIFT, PLAYER_STRUCT_SIZE,
    POSITIONS,
};

#[test]
fn schema_offsets_match_fm24_layout() {
    assert_eq!(HUMAN_MANAGER_SHIFT, FM24.human_manager_shift as u64);
    assert_eq!(PLAYER_STRUCT_SIZE, FM24.player_struct_size as u64);
    assert_eq!(
        CLUB_NAME_OFFSET,
        FM24.offset_of("c_full_name").expect("c_full_name 已映射") as u64
    );
    assert_eq!(
        CA_OFFSET,
        FM24.offset_of("p_ca").expect("p_ca 已映射") as u64
    );
    assert_eq!(
        PA_OFFSET,
        FM24.offset_of("p_pa").expect("p_pa 已映射") as u64
    );
    assert_eq!(
        DOB_OFFSET,
        FM24.offset_of("p_dob").expect("p_dob 已映射") as u64
    );
}

#[test]
fn positions_match_fm24_schema() {
    let expected: Vec<(&'static str, u64)> = FM24
        .fields_for_category(Entity::Player, Category::Positions)
        .into_iter()
        .map(|field| (field.label, field.offset.expect("位置字段已映射").offset()))
        .collect();
    assert_eq!(POSITIONS.as_slice(), expected.as_slice());
}

#[test]
fn player_struct_read_covers_shifted_attributes() {
    let attribute_len = PLAYER_ATTRIBUTES_END - PLAYER_ATTRIBUTES_BEGIN;
    for shift in [0, PLAYER_COACH_SHIFT] {
        let start = PLAYER_ATTRIBUTES_BEGIN
            .checked_sub(shift)
            .expect("属性区间位于读取起点之后");
        assert!(start + attribute_len <= PLAYER_STRUCT_SIZE);
    }
}

#[test]
fn attributes_range_covers_ca_pa_and_positions() {
    let ca = FM24.offset_of("p_ca").expect("p_ca 已映射") as u64;
    let pa = FM24.offset_of("p_pa").expect("p_pa 已映射") as u64;
    assert_eq!(PLAYER_ATTRIBUTES_BEGIN, ca);
    assert!((PLAYER_ATTRIBUTES_BEGIN..PLAYER_ATTRIBUTES_END).contains(&PA_OFFSET));
    assert!((PLAYER_ATTRIBUTES_BEGIN..PLAYER_ATTRIBUTES_END).contains(&pa));
    assert!(pa + 2 <= PLAYER_ATTRIBUTES_END);
    for field in FM24.fields_for_category(Entity::Player, Category::Positions) {
        let offset = field.offset.expect("位置字段已映射").offset();
        assert!(
            (PLAYER_ATTRIBUTES_BEGIN..PLAYER_ATTRIBUTES_END).contains(&offset),
            "{}",
            field.label
        );
    }
}
