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
fn player_struct_read_covers_all_fields() {
    let mut fields = vec![(CA_OFFSET, true), (PA_OFFSET, true), (DOB_OFFSET, false)];
    fields.extend(POSITIONS.iter().map(|&(_, offset)| (offset, true)));
    let attributes_len = PLAYER_ATTRIBUTES_END - PLAYER_ATTRIBUTES_BEGIN;
    for shift in [0, PLAYER_COACH_SHIFT] {
        let start = PLAYER_ATTRIBUTES_BEGIN - shift;
        assert!(start + attributes_len <= PLAYER_STRUCT_SIZE);
        for &(offset, shifted) in &fields {
            let start = if shifted {
                offset.checked_sub(shift).expect("字段位于读取起点之后")
            } else {
                offset
            };
            assert!(start + 4 <= PLAYER_STRUCT_SIZE);
        }
    }
}
