//! 用户设置：保存在 `%APPDATA%\fm24-tool\settings.json`。

use std::fs;
use std::path::PathBuf;

use anyhow::Result;
use serde::{Deserialize, Serialize};

/// 用户设置；以后增加设置项时直接加字段，旧文件缺失的字段读取时使用默认值。
#[derive(Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Settings {
    /// CA 增长年龄上限：达到或超过该年龄不再提升 CA。
    pub(crate) max_age: u8,
    /// 低于该年龄时 CA 阈值为 PA 的 70%（向下截断）。
    pub(crate) age_young: u8,
    /// 低于该年龄时 CA 阈值为 PA 的 80%（向下截断）。
    pub(crate) age_mid: u8,
    /// 低于该年龄时 CA 阈值为 PA 的 90%（向下截断）。
    pub(crate) age_old: u8,
    /// 每月 CA 提升量。
    pub(crate) ca_gain: u8,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            max_age: 24,
            age_young: 18,
            age_mid: 20,
            age_old: 22,
            ca_gain: 1,
        }
    }
}

impl Settings {
    /// 设置值是否有效：四个年龄在 10-60 岁之间且按 70% ≤ 80% ≤ 90% ≤ 年龄上限排列，
    /// 每月增量为 1-200。
    fn is_valid(&self) -> bool {
        (10..=60).contains(&self.age_young)
            && (10..=60).contains(&self.age_mid)
            && (10..=60).contains(&self.age_old)
            && (10..=60).contains(&self.max_age)
            && self.age_young <= self.age_mid
            && self.age_mid <= self.age_old
            && self.age_old <= self.max_age
            && (1..=200).contains(&self.ca_gain)
    }

    /// 计算预期 CA：达到或超过年龄上限时为当前 CA；否则为当前 CA 加上
    /// `min(年龄上限 - 年龄, 1) * 12 * 每月增量`，向下取整。
    pub(crate) fn calculate_expected_ca(&self, age: f64, ca: u16) -> u16 {
        let remaining_years = (f64::from(self.max_age) - age).clamp(0.0, 1.0);
        let projected = f64::from(ca) + remaining_years * 12.0 * f64::from(self.ca_gain);
        projected.floor() as u16
    }

    /// 计算预期 PA：达到或超过年龄上限时为当前 CA；否则为当前 CA 加上
    /// `min(年龄上限 - 年龄, 3) * 12 * 每月增量`，向下取整且不超过 PA。
    pub(crate) fn calculate_expected_pa(&self, age: f64, ca: u16, pa: u16) -> u16 {
        let remaining_years = (f64::from(self.max_age) - age).clamp(0.0, 3.0);
        let projected = f64::from(ca) + remaining_years * 12.0 * f64::from(self.ca_gain);
        projected.floor().min(f64::from(pa)) as u16
    }

    /// 计算球员当前年龄对应的 CA 阈值：低于三档分界年龄时分别为 PA 的 70%/80%/90%
    /// （向下截断），低于年龄上限时为 PA 的 100%，达到年龄上限时为当前 CA。
    pub(crate) fn calculate_ca_limit(&self, age: f64, ca: u16, pa: u16) -> u16 {
        let percent = if age < f64::from(self.age_young) {
            70
        } else if age < f64::from(self.age_mid) {
            80
        } else if age < f64::from(self.age_old) {
            90
        } else if age < f64::from(self.max_age) {
            100
        } else {
            return ca;
        };
        (u32::from(pa) * percent / 100) as u16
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
        None => {
            log::warn!("设置文件缺失或无效，已恢复默认值");
            write_settings(Settings::default())
        }
    }
}

/// 保存设置；值无效或写入失败时用默认值重新生成并返回实际生效的设置。
pub(crate) fn write_settings(mut settings: Settings) -> Settings {
    if !settings.is_valid() {
        log::warn!("设置值无效，已恢复默认值");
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
                log::warn!("写入设置失败，已恢复默认值：{error:#}");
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

#[cfg(test)]
mod tests;
