//! 球员位置字段：上游 schema 中的 15 个位置字段及显示缩写。

/// 上游 schema 中的 15 个位置字段：字段键与显示缩写，顺序固定用于同熟悉度排序。
pub const POSITION_FIELDS: [(&str, &str); 15] = [
    ("pos_gk", "GK"),
    ("pos_sw", "SW"),
    ("pos_dl", "DL"),
    ("pos_dc", "DC"),
    ("pos_dr", "DR"),
    ("pos_dm", "DM"),
    ("pos_ml", "ML"),
    ("pos_mc", "MC"),
    ("pos_mr", "MR"),
    ("pos_aml", "AML"),
    ("pos_amc", "AMC"),
    ("pos_amr", "AMR"),
    ("pos_st", "ST"),
    ("pos_wbl", "WBL"),
    ("pos_wbr", "WBR"),
];
