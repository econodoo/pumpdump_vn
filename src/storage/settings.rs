use crate::domain::{DEFAULT_VND_PER_USD, MAX_VND_PER_USD, MIN_VND_PER_USD};
use serde_json::Value;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

const MAX_SETTINGS_BYTES: u64 = 4 * 1024 * 1024;

pub(crate) fn settings(file: &Path) -> Option<Value> {
    let mut buffer = Vec::new();
    File::open(file)
        .ok()?
        .take(MAX_SETTINGS_BYTES + 1)
        .read_to_end(&mut buffer)
        .ok()?;
    if buffer.len() as u64 > MAX_SETTINGS_BYTES {
        return None;
    }
    let bytes = buffer.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(&buffer);
    serde_json::from_slice(bytes).ok()
}

pub(crate) fn read_preset(data: &Value, key: &str, count: usize, default: usize) -> usize {
    data.get(key)
        .and_then(Value::as_u64)
        .and_then(|value| usize::try_from(value).ok())
        .filter(|&value| value < count)
        .unwrap_or(default)
}

pub(crate) fn read_exchange_rate(data: &Value) -> i64 {
    data.get("vndPerUsd")
        .and_then(Value::as_i64)
        .filter(|&r| (MIN_VND_PER_USD..=MAX_VND_PER_USD).contains(&r))
        .unwrap_or(DEFAULT_VND_PER_USD)
}

fn failure(stage: &'static str, error: io::Error) -> (&'static str, i32) {
    (stage, error.raw_os_error().unwrap_or_default())
}

#[cfg(windows)]
fn replace_file(from: &Path, to: &Path) -> Result<(), (&'static str, i32)> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::{
        MoveFileExW, MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH,
    };
    let wide = |p: &Path| p.as_os_str().encode_wide().chain([0]).collect::<Vec<_>>();
    let from_w = wide(from);
    let to_w = wide(to);
    if unsafe {
        MoveFileExW(
            from_w.as_ptr(),
            to_w.as_ptr(),
            MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
        )
    } == 0
    {
        return Err(failure("replace_win32", io::Error::last_os_error()));
    }
    Ok(())
}

#[cfg(not(windows))]
fn replace_file(from: &Path, to: &Path) -> Result<(), (&'static str, i32)> {
    fs::rename(from, to).map_err(|err| failure("replace_unix", err))
}

pub(crate) fn save_settings(
    path: &Path,
    bid: usize,
    ask: usize,
    sell_shares: usize,
    buy_percent: usize,
    percent_mode: Option<bool>,
    vnd_per_usd: i64,
) -> Result<(), (&'static str, i32)> {
    let mut temp = path.as_os_str().to_os_string();
    temp.push(".tmp");
    let temp = PathBuf::from(temp);
    let mut data = serde_json::json!({
        "quickBuyShares": bid,
        "quickSellPercent": ask,
        "quickSellShares": sell_shares,
        "buyPercent": buy_percent,
        "vndPerUsd": vnd_per_usd,
    });
    if let Some(percent) = percent_mode {
        data["percentMode"] = Value::from(percent);
    }
    let bytes = serde_json::to_vec_pretty(&data).map_err(|_| ("serialize", 0))?;
    let mut out = File::create(&temp).map_err(|err| failure("open_errno", err))?;
    out.write_all(&bytes)
        .map_err(|err| failure("write_errno", err))?;
    out.flush().map_err(|err| failure("write_errno", err))?;
    drop(out);

    if fs::read(&temp).map_err(|_| ("verify", 0))? != bytes {
        return Err(("verify", 0));
    }
    replace_file(&temp, path)
}
