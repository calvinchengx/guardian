//! Cache paths and atomic JSON writes.

use anyhow::{Context, Result};
use serde::Serialize;
use std::fs::File;
use std::io::Write;
use std::path::Path;

/// Unix-only: seconds since 1970-01-01 UTC from calendar parts (for tests and metadata age).
pub fn date_to_epoch(year: i32, month: u8, day: u8) -> Option<i64> {
    if !(1..=12).contains(&month) || day == 0 {
        return None;
    }
    let is_leap = |y: i32| -> bool { (y % 4 == 0 && y % 100 != 0) || (y % 400 == 0) };

    let days_per_month = [
        31,
        if is_leap(year) { 29 } else { 28 },
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    if day > days_per_month[(month - 1) as usize] {
        return None;
    }

    let mut days: i64 = 0;
    for y in 1970..year {
        days += if is_leap(y) { 366 } else { 365 };
    }
    for m in 1..month {
        days += days_per_month[(m - 1) as usize] as i64;
    }
    days += (day - 1) as i64;
    Some(days * 86_400)
}

/// Write JSON atomically: temp file in same directory, then rename.
pub fn atomic_write_json_checked<T: Serialize>(path: &Path, data: &T) -> Result<()> {
    let dir = path.parent().context("path has no parent")?;
    let name = path.file_name().context("path has no file name")?;
    let mut tmp = dir.join(name);
    tmp.set_extension("json.tmp");
    {
        let mut f = File::create(&tmp).with_context(|| format!("create {}", tmp.display()))?;
        let bytes = serde_json::to_vec_pretty(data).context("serialize JSON")?;
        f.write_all(&bytes).with_context(|| format!("write {}", tmp.display()))?;
        f.sync_all().ok();
    }
    std::fs::rename(&tmp, path).with_context(|| format!("rename {} -> {}", tmp.display(), path.display()))?;
    Ok(())
}

pub fn atomic_write_json<T: Serialize>(path: &Path, data: &T) {
    let _ = atomic_write_json_checked(path, data);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn epoch_unix_epoch() {
        assert_eq!(date_to_epoch(1970, 1, 1), Some(0));
    }

    #[test]
    fn epoch_leap_day_2024() {
        assert_eq!(date_to_epoch(2024, 2, 29), Some(1709164800));
    }

    #[test]
    fn epoch_invalid_feb_29_non_leap() {
        assert_eq!(date_to_epoch(2023, 2, 29), None);
    }

    #[test]
    fn atomic_write_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("data.json");
        let v = serde_json::json!({"k": 1});
        atomic_write_json_checked(&p, &v).unwrap();
        let read: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&p).unwrap()).unwrap();
        assert_eq!(read, v);
    }
}
