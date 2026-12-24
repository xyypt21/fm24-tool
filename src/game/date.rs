//! 游戏内日期换算与一位小数年龄计算。

use anyhow::{Result, anyhow, bail};
use time::{Date, Month};

use crate::game_date::GameDate;

/// 将游戏内日期（年内第几天）转换为日历日期；日期无效时报错。
pub(crate) fn calendar_date(date: GameDate) -> Result<Date> {
    Date::from_ordinal_date(i32::from(date.year), date.day)
        .map_err(|error| anyhow!("日期无效（{} 年第 {} 天）：{error}", date.year, date.day))
}

/// 返回指定年份的生日；2 月 29 日出生者在非闰年按 3 月 1 日过生日。
fn birthday_in_year(dob: Date, year: i32) -> Option<Date> {
    Date::from_calendar_date(year, dob.month(), dob.day())
        .ok()
        .or_else(|| {
            (dob.month() == Month::February && dob.day() == 29)
                .then(|| Date::from_calendar_date(year, Month::March, 1).ok())
                .flatten()
        })
}

/// 计算保留一位小数的年龄：满岁数加上一岁区间内已过天数占该区间总天数的比例。
///
/// 一岁区间按实际日历天数计算（闰年为 366 天），2 月 29 日出生者在非闰年
/// 按 3 月 1 日过生日。结果向下截断到一位小数，生日前不会提前进位成整岁。
pub(crate) fn decimal_age(dob: Date, today: Date) -> Result<f64> {
    if dob > today {
        bail!("生日晚于游戏日期");
    }
    let mut years = today.year() - dob.year();
    let mut birthday =
        birthday_in_year(dob, today.year()).ok_or_else(|| anyhow!("出生日期超出可计算范围"))?;
    if today < birthday {
        years -= 1;
        birthday = birthday_in_year(dob, today.year() - 1)
            .ok_or_else(|| anyhow!("出生日期超出可计算范围"))?;
    }
    let next_birthday = birthday_in_year(dob, birthday.year() + 1)
        .ok_or_else(|| anyhow!("出生日期超出可计算范围"))?;
    let elapsed = today.to_julian_day() - birthday.to_julian_day();
    let interval = next_birthday.to_julian_day() - birthday.to_julian_day();

    let age = years as f64 + elapsed as f64 / interval as f64;
    // 向下截断到一位小数，避免生日前被四舍五入成整岁。
    Ok((age * 10.0).floor() / 10.0)
}

#[cfg(test)]
mod tests;
