//! 集中声明需要引入的上游 fm-editor 模块。
//!
//! 上游源码位于 git submodule `upstream/fm-editor`，这里通过 `#[path]`
//! 原样编译所需文件，不修改上游内容。

// 上游包含 FM24/26/27 的字段定义，本项目只用到其中一部分，未使用的定义属正常情况。
#![allow(dead_code, unused_imports)]
// 上游为只读子模块，不纳入本项目生成的 rustdoc。
#![doc(hidden)]
// 上游历史注释不满足 rustdoc 校验，仅对其模块内屏蔽相关警告。
#![allow(rustdoc::broken_intra_doc_links, rustdoc::invalid_html_tags)]

#[path = "../../upstream/fm-editor/src/bridge/mod.rs"]
pub(crate) mod bridge;
#[path = "../../upstream/fm-editor/src/cache.rs"]
pub(crate) mod cache;
#[path = "../../upstream/fm-editor/src/club.rs"]
pub(crate) mod club;
#[path = "../../upstream/fm-editor/src/club_policy.rs"]
pub(crate) mod club_policy;
#[path = "../../upstream/fm-editor/src/fields/mod.rs"]
pub(crate) mod fields;
#[path = "../../upstream/fm-editor/src/game_date.rs"]
pub(crate) mod game_date;
#[path = "../../upstream/fm-editor/src/game_version.rs"]
pub(crate) mod game_version;
#[path = "../../upstream/fm-editor/src/person.rs"]
pub(crate) mod person;
#[path = "../../upstream/fm-editor/src/player.rs"]
pub(crate) mod player;
#[path = "../../upstream/fm-editor/src/process/mod.rs"]
pub(crate) mod process;
#[path = "../../upstream/fm-editor/src/staff.rs"]
pub(crate) mod staff;
