//! 内存指针数组读取。

use anyhow::{Result, anyhow};

use super::memory::read_u64;
use crate::process::FmProcess;

/// 读取 `base + begin_off` 到 `base + end_off` 的指针数组；空数组返回空列表。
pub(super) fn read_pointer_vector(
    fm: &FmProcess,
    base: u64,
    begin_off: u64,
    end_off: u64,
    label: &str,
) -> Result<Vec<u64>> {
    let begin = read_u64(fm, base + begin_off)?;
    let end = read_u64(fm, base + end_off)?;
    if begin == 0 && end == 0 {
        return Ok(Vec::new());
    }
    if begin == 0 || end < begin || (end - begin) % 8 != 0 {
        return Err(anyhow!(
            "{label}指针表异常：begin=0x{begin:X}, end=0x{end:X}"
        ));
    }
    let count = ((end - begin) / 8) as usize;
    let mut values = Vec::with_capacity(count);
    for index in 0..count {
        values.push(read_u64(fm, begin + index as u64 * 8)?);
    }
    Ok(values)
}
