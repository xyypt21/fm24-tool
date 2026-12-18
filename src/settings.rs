//! 用户设置：CA 增长的年龄上限，保存在 `%APPDATA%\fm24-tool\settings.json`。

use std::fs;
use std::path::PathBuf;

use anyhow::Result;
use serde::{Deserialize, Serialize};

/// 默认年龄上限：低于该年龄（不含）才提升 CA。
const DEFAULT_MAX_AGE: u8 = 24;
/// 允许设置的年龄上限范围。
const MIN_MAX_AGE: u8 = 10;
const MAX_MAX_AGE: u8 = 60;

#[derive(Serialize, Deserialize)]
struct Settings {
    max_age: u8,
}

/// 读取年龄上限；读取失败或值无效时用默认值重新生成设置文件并返回默认值。
pub(crate) fn load_max_age() -> u8 {
    let stored = fs::read_to_string(find_settings_path())
        .ok()
        .and_then(|text| serde_json::from_str::<Settings>(&text).ok())
        .map(|settings| settings.max_age)
        .filter(|max_age| (MIN_MAX_AGE..=MAX_MAX_AGE).contains(max_age));
    stored.unwrap_or_else(|| {
        reset_settings();
        DEFAULT_MAX_AGE
    })
}

/// 保存年龄上限；值无效或写入失败时用默认值重新生成设置文件并返回默认值。
pub(crate) fn save_max_age(max_age: u8) -> u8 {
    if (MIN_MAX_AGE..=MAX_MAX_AGE).contains(&max_age) {
        match write_settings(max_age) {
            Ok(()) => return max_age,
            Err(error) => {
                log::warn!("保存设置失败：{error:#}，重置为默认年龄上限 {DEFAULT_MAX_AGE}");
            }
        }
    }
    reset_settings();
    DEFAULT_MAX_AGE
}

/// 用默认值重新生成设置文件。
fn reset_settings() {
    if let Err(error) = write_settings(DEFAULT_MAX_AGE) {
        log::warn!("重新生成设置文件失败：{error:#}");
    }
}

/// 写入设置文件；先写临时文件再重命名，避免读到写了一半的内容。
fn write_settings(max_age: u8) -> Result<()> {
    let path = find_settings_path();
    fs::create_dir_all(path.parent().expect("设置文件一定有父目录"))?;
    let temp = path.with_extension("tmp");
    fs::write(&temp, serde_json::to_string(&Settings { max_age })?)?;
    fs::rename(temp, path)?;
    Ok(())
}

/// 返回 `%APPDATA%\fm24-tool\settings.json` 路径。
fn find_settings_path() -> PathBuf {
    let appdata = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(dirs::config_dir)
        .unwrap_or_else(std::env::temp_dir);
    appdata.join("fm24-tool").join("settings.json")
}
