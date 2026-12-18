//! 用户设置：保存在 `%APPDATA%\fm24-tool\settings.json`。

use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::PathBuf;

use anyhow::{Result, anyhow, bail};
use serde::{Deserialize, Deserializer, Serialize};

use crate::game::POSITION_FIELDS;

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
    /// 球队位置人数：位置缩写 -> 人数，总人数必须为 11。
    #[serde(
        default = "build_default_team_positions",
        deserialize_with = "deserialize_team_positions"
    )]
    pub(crate) team_positions: BTreeMap<String, u8>,
}

/// 默认球队位置人数：GK 1、DL 1、DC 2、DR 1、DM 2、AML 1、AMC 1、AMR 1、ST 1，其余为 0。
fn build_default_team_positions() -> BTreeMap<String, u8> {
    [
        ("GK", 1),
        ("SW", 0),
        ("DL", 1),
        ("DC", 2),
        ("DR", 1),
        ("DM", 2),
        ("ML", 0),
        ("MC", 0),
        ("MR", 0),
        ("AML", 1),
        ("AMC", 1),
        ("AMR", 1),
        ("ST", 1),
        ("WBL", 0),
        ("WBR", 0),
    ]
    .into_iter()
    .map(|(position, count)| (position.to_string(), count))
    .collect()
}

/// 兼容旧版字符串格式 `1GK,1DL,...`，同时接受新版位置到人数的映射。
fn deserialize_team_positions<'de, D>(
    deserializer: D,
) -> std::result::Result<BTreeMap<String, u8>, D::Error>
where
    D: Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Input {
        Map(BTreeMap<String, u8>),
        Text(String),
    }

    match Input::deserialize(deserializer)? {
        Input::Map(map) => Ok(map),
        Input::Text(text) => parse_legacy_team_positions(&text).map_err(serde::de::Error::custom),
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            max_age: 24,
            age_young: 18,
            age_mid: 20,
            age_old: 22,
            ca_gain: 1,
            team_positions: build_default_team_positions(),
        }
    }
}

impl Settings {
    /// 设置值是否有效：四个年龄在 10-60 岁之间且按 70% ≤ 80% ≤ 90% ≤ 年龄上限排列，
    /// 每月增量为 1-200，球队位置设置只包含已知位置且总人数为 11。
    fn is_valid(&self) -> bool {
        (10..=60).contains(&self.age_young)
            && (10..=60).contains(&self.age_mid)
            && (10..=60).contains(&self.age_old)
            && (10..=60).contains(&self.max_age)
            && self.age_young <= self.age_mid
            && self.age_mid <= self.age_old
            && self.age_old <= self.max_age
            && (1..=200).contains(&self.ca_gain)
            && validate_team_positions(&self.team_positions).is_ok()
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

/// 校验球队位置人数：位置缩写必须有效，总人数必须为 11。
pub(crate) fn validate_team_positions(positions: &BTreeMap<String, u8>) -> Result<()> {
    let mut total = 0u16;
    for (position, count) in positions {
        if !POSITION_FIELDS
            .iter()
            .any(|&(_, label)| label == position.as_str())
        {
            bail!("未知的位置缩写：{position}");
        }
        total += u16::from(*count);
    }
    if total != 11 {
        bail!("球队位置总数必须为 11，当前为 {total}");
    }
    Ok(())
}

/// 解析旧版字符串格式的球队位置设置（如 `1GK,2DC`），缺失的位置按 0 补齐。
fn parse_legacy_team_positions(value: &str) -> Result<BTreeMap<String, u8>> {
    let mut positions = build_default_team_positions();
    for count in positions.values_mut() {
        *count = 0;
    }
    let mut seen = HashSet::new();
    for part in value.split(',') {
        let part = part.trim();
        if part.is_empty() {
            bail!("球队位置设置包含空项");
        }
        let split = part
            .find(|c: char| !c.is_ascii_digit())
            .ok_or_else(|| anyhow!("球队位置项缺少位置缩写：{part}"))?;
        let (count_text, position_text) = part.split_at(split);
        if count_text.is_empty() {
            bail!("球队位置项缺少人数：{part}");
        }
        let count: u8 = count_text
            .parse()
            .map_err(|_| anyhow!("球队位置项人数无效：{part}"))?;
        let position = position_text.trim().to_ascii_uppercase();
        if position.is_empty() {
            bail!("球队位置项缺少位置缩写：{part}");
        }
        if count == 0 {
            bail!("球队位置项人数必须大于 0：{part}");
        }
        if !POSITION_FIELDS
            .iter()
            .any(|&(_, label)| label == position.as_str())
        {
            bail!("未知的位置缩写：{position}");
        }
        if !seen.insert(position.clone()) {
            bail!("球队位置重复：{position}");
        }
        positions.insert(position, count);
    }
    validate_team_positions(&positions)?;
    Ok(positions)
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
