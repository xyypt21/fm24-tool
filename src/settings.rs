//! 用户设置：CA 增长的年龄上限，保存在 `%APPDATA%\fm24-tool\settings.json`。

use std::fs;
use std::path::PathBuf;

use anyhow::{Result, anyhow, bail};
use serde::{Deserialize, Serialize};

/// 默认年龄上限：低于该年龄（不含）才提升 CA。
const DEFAULT_MAX_AGE: u8 = 24;
/// 年龄上限允许的最小值。
const MIN_MAX_AGE: u8 = 10;
/// 年龄上限允许的最大值。
const MAX_MAX_AGE: u8 = 60;

#[derive(Serialize, Deserialize)]
struct StoredSettings {
    max_age: u8,
}

/// 读取年龄上限；文件不存在或无效时用默认值重新生成设置文件并返回默认值。
pub(crate) fn load_max_age() -> u8 {
    let Ok(path) = find_settings_path() else {
        return DEFAULT_MAX_AGE;
    };
    let stored = fs::read_to_string(&path)
        .ok()
        .and_then(|text| serde_json::from_str::<StoredSettings>(&text).ok())
        .map(|stored| stored.max_age)
        .filter(|max_age| (MIN_MAX_AGE..=MAX_MAX_AGE).contains(max_age));
    match stored {
        Some(max_age) => max_age,
        None => {
            reset_settings();
            DEFAULT_MAX_AGE
        }
    }
}

/// 校验并保存年龄上限；写入失败时用默认值重新生成设置文件并返回默认值。
pub(crate) fn save_max_age(max_age: u8) -> Result<u8> {
    if !(MIN_MAX_AGE..=MAX_MAX_AGE).contains(&max_age) {
        bail!("年龄上限必须在 {MIN_MAX_AGE}-{MAX_MAX_AGE} 岁之间");
    }
    if let Err(error) = write_settings(max_age) {
        log::warn!("保存设置失败：{error:#}");
        reset_settings();
        return Ok(DEFAULT_MAX_AGE);
    }
    Ok(max_age)
}

/// 用默认年龄上限重新生成设置文件。
fn reset_settings() {
    if let Err(error) = write_settings(DEFAULT_MAX_AGE) {
        log::warn!("重置设置文件失败：{error:#}");
    }
}

/// 写入年龄上限设置文件。
fn write_settings(max_age: u8) -> Result<()> {
    let path = find_settings_path()?;
    let dir = path.parent().ok_or_else(|| anyhow!("设置路径无效"))?;
    fs::create_dir_all(dir)?;
    let temp = dir.join("settings.json.tmp");
    fs::write(
        &temp,
        serde_json::to_string_pretty(&StoredSettings { max_age })?,
    )?;
    fs::rename(&temp, &path)?;
    Ok(())
}

/// 定位 `%APPDATA%\fm24-tool\settings.json` 设置文件路径。
fn find_settings_path() -> Result<PathBuf> {
    let appdata = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(dirs::config_dir)
        .ok_or_else(|| anyhow!("无法确定 APPDATA 目录"))?;
    Ok(appdata.join("fm24-tool").join("settings.json"))
}

#[cfg(test)]
mod tests;
