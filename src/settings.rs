//! 用户设置：保存在 `%APPDATA%\fm24-tool\settings.json`。

use std::fs;
use std::path::PathBuf;

use anyhow::Result;
use serde::{Deserialize, Serialize};

/// 用户设置；以后增加设置项时直接加字段，旧文件缺失的字段读取时使用默认值。
#[derive(Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Settings {
    /// CA 增长年龄上限：低于该年龄（不含）才提升。
    pub(crate) max_age: u8,
    /// 每月 CA 提升量。
    pub(crate) ca_gain: u8,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            max_age: 24,
            ca_gain: 1,
        }
    }
}

impl Settings {
    /// 设置值是否有效。
    fn is_valid(&self) -> bool {
        (10..=60).contains(&self.max_age) && (1..=200).contains(&self.ca_gain)
    }
}

/// 读取设置；文件缺失、解析失败或值无效时用默认值重新生成并返回默认设置。
pub(crate) fn read_settings() -> Settings {
    let stored = fs::read_to_string(find_settings_path())
        .ok()
        .and_then(|text| serde_json::from_str::<Settings>(&text).ok())
        .filter(Settings::is_valid);
    match stored {
        Some(settings) => settings,
        None => write_settings(Settings::default()),
    }
}

/// 保存设置；值无效或写入失败时用默认值重新生成并返回实际生效的设置。
pub(crate) fn write_settings(mut settings: Settings) -> Settings {
    if !settings.is_valid() {
        settings = Settings::default();
    }
    for _ in 0..=1 {
        let path = find_settings_path();
        let result: Result<()> = (|| {
            fs::create_dir_all(path.parent().expect("设置文件一定有父目录"))?;
            let temp = path.with_extension("tmp");
            fs::write(&temp, serde_json::to_string(&settings)?)?;
            fs::rename(temp, path)?;
            Ok(())
        })();
        match result {
            Ok(()) => return settings,
            Err(error) => {
                log::warn!("写入设置失败：{error:#}");
                settings = Settings::default();
            }
        }
    }
    settings
}

/// 返回 `%APPDATA%\fm24-tool\settings.json` 路径。
fn find_settings_path() -> PathBuf {
    let appdata = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(dirs::config_dir)
        .unwrap_or_else(std::env::temp_dir);
    appdata.join("fm24-tool").join("settings.json")
}
