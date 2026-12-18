//! 用户设置：CA 增长的年龄上限，保存在 `%APPDATA%\fm24-tool\settings.json`。

use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicU8;

use anyhow::{Result, anyhow, bail};
use serde::{Deserialize, Serialize};

/// 默认年龄上限：低于该年龄（不含）才提升 CA。
const DEFAULT_MAX_AGE: u8 = 24;
/// 年龄上限允许的最小值。
const MIN_MAX_AGE: u8 = 10;
/// 年龄上限允许的最大值。
const MAX_MAX_AGE: u8 = 60;

/// 后台线程与网页共享的年龄上限。
pub(crate) type SharedSettings = Arc<AtomicU8>;

#[derive(Serialize, Deserialize)]
struct StoredSettings {
    max_age: u8,
}

/// 启动时读取年龄上限；文件不存在或无效时使用默认的 24 岁。
pub(crate) fn load_settings() -> SharedSettings {
    let path = match find_settings_dir() {
        Ok(dir) => dir.join("settings.json"),
        Err(error) => {
            log::warn!("{error:#}，使用默认年龄上限 {DEFAULT_MAX_AGE}");
            return Arc::new(AtomicU8::new(DEFAULT_MAX_AGE));
        }
    };
    let max_age = match fs::read_to_string(&path) {
        Ok(text) => match serde_json::from_str::<StoredSettings>(&text) {
            Ok(stored) if (MIN_MAX_AGE..=MAX_MAX_AGE).contains(&stored.max_age) => stored.max_age,
            _ => {
                log::warn!(
                    "设置文件 {} 无效，使用默认年龄上限 {DEFAULT_MAX_AGE}",
                    path.display()
                );
                DEFAULT_MAX_AGE
            }
        },
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => DEFAULT_MAX_AGE,
        Err(error) => {
            log::warn!(
                "读取设置文件 {} 失败：{error}，使用默认年龄上限 {DEFAULT_MAX_AGE}",
                path.display()
            );
            DEFAULT_MAX_AGE
        }
    };
    Arc::new(AtomicU8::new(max_age))
}

/// 校验年龄上限并保存到 `%APPDATA%\fm24-tool\settings.json`。
pub(crate) fn save_max_age(max_age: u8) -> Result<()> {
    if !(MIN_MAX_AGE..=MAX_MAX_AGE).contains(&max_age) {
        bail!("年龄上限必须在 {MIN_MAX_AGE}-{MAX_MAX_AGE} 岁之间");
    }
    let dir = find_settings_dir()?;
    fs::create_dir_all(&dir)
        .map_err(|error| anyhow!("无法创建设置目录 {}：{error}", dir.display()))?;
    let path = dir.join("settings.json");
    let json = serde_json::to_string_pretty(&StoredSettings { max_age })?;
    fs::write(&path, json)
        .map_err(|error| anyhow!("无法写入设置文件 {}：{error}", path.display()))?;
    Ok(())
}

/// 定位 `%APPDATA%\fm24-tool` 设置目录。
fn find_settings_dir() -> Result<PathBuf> {
    let appdata = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(dirs::config_dir)
        .ok_or_else(|| anyhow!("无法确定 APPDATA 目录"))?;
    Ok(appdata.join("fm24-tool"))
}

#[cfg(test)]
mod tests;
