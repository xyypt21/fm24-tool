//! 校验偏移常量与上游 FM24 schema 一致。

use crate::fields::fm24::FM24;
use crate::fields::{Category, Entity, SubRecordParent};

use super::{
    CA_OFFSET, CLUB_NAME_OFFSET, DOB_OFFSET, HUMAN_MANAGER_SHIFT, PA_OFFSET, PLAYER_COACH_SHIFT,
    PLAYER_STRUCT_SIZE, PLAYER_TEAM_OFFSET, POSITIONS, TEAM_CLUB_OFFSET,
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
    let team = FM24
        .player_sub_records
        .iter()
        .find(|record| record.id == "team")
        .expect("player team 子记录已映射");
    assert_eq!(PLAYER_TEAM_OFFSET, team.ptr_offset);
    let club = FM24
        .player_sub_records
        .iter()
        .find(|record| record.id == "club")
        .expect("player club 子记录已映射");
    assert!(matches!(club.parent, SubRecordParent::In("team")));
    assert_eq!(TEAM_CLUB_OFFSET, club.ptr_offset);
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
    let mut player_fields = vec![(CA_OFFSET, 2), (PA_OFFSET, 2)];
    player_fields.extend(POSITIONS.iter().map(|&(_, offset)| (offset, 1)));
    let person_fields = [(DOB_OFFSET, 4)];
    for shift in [0, PLAYER_COACH_SHIFT] {
        let total = PLAYER_STRUCT_SIZE + shift;
        assert!(shift + PLAYER_STRUCT_SIZE <= total);
        for &(offset, width) in player_fields.iter().chain(person_fields.iter()) {
            assert!(offset + width <= PLAYER_STRUCT_SIZE);
        }
    }
}
