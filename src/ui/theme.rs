pub(super) const BLACK: u32 = 0x090a0b;
pub(super) const WHITE: u32 = 0xf5f6f7;
pub(super) const MUTED: u32 = 0xa7a8b1;
pub(super) const MINT: u32 = 0x87efaf;
pub(super) const RED: u32 = 0xff6480;
pub(super) const GOLD: u32 = 0xffcd00;
pub(super) const AMBER_BG: u32 = 0x332711;
pub(super) const VN_RED: u32 = 0xda251d;
pub(super) const META_SIZE: f32 = 14.;
pub(super) const SCREEN_TITLE: f32 = 23.;
pub(super) const PANEL: u32 = 0x181a1d;

/// Convert integer VND to exact USD cents using integer division (default 1,000 VND = $1.00,
/// so 44,200 VND -> 4420 cents -> "$44.20").
fn vnd_to_cents(vnd: i64, vnd_per_usd: i64) -> u128 {
    let rate = vnd_per_usd.max(1) as u128;
    let abs = vnd.unsigned_abs() as u128;
    (abs * 100 + rate / 2) / rate
}

/// Format an integer VND amount as readable USD at the configured rate (e.g. `44,200 VND` -> `$44.20`).
pub(super) fn format_usd(vnd: i64, vnd_per_usd: i64) -> String {
    let sign = if vnd < 0 { "−" } else { "" };
    let cents = vnd_to_cents(vnd, vnd_per_usd);
    let dollars = (cents / 100) as u64;
    let rem = (cents % 100) as u64;
    format!("{sign}${}.{rem:02}", group_u64(dollars))
}

/// Format a signed VND amount as USD (e.g. `+$14.50` or `−$20.00`).
pub(super) fn format_signed_usd(vnd: i64, vnd_per_usd: i64) -> String {
    let prefix = if vnd < 0 { "−" } else { "+" };
    let cents = vnd_to_cents(vnd, vnd_per_usd);
    let dollars = (cents / 100) as u64;
    let rem = (cents % 100) as u64;
    format!("{prefix}${}.{rem:02}", group_u64(dollars))
}

/// Compact USD formatter for tight header pills & cards (e.g. `$1.50M`, `$47.10`).
pub(super) fn short_usd(vnd: i64, vnd_per_usd: i64) -> String {
    let rate = vnd_per_usd.max(1) as f64;
    let val = vnd as f64 / rate;
    let sign = if val < 0.0 { "−" } else { "" };
    let abs = val.abs();
    if abs >= 1_000_000_000.0 {
        format!("{sign}${:.2}B", abs / 1e9)
    } else if abs >= 1_000_000.0 {
        format!("{sign}${:.2}M", abs / 1e6)
    } else if abs >= 100_000.0 {
        format!("{sign}${:.1}K", abs / 1e3)
    } else {
        format_usd(vnd, vnd_per_usd)
    }
}

/// Format an integer VND amount with thousands separators (e.g. `47,100 VND`).
pub(super) fn format_vnd(value: i64) -> String {
    format!("{} VND", group_i64(value))
}

/// Compact VND formatter (e.g. `10.0M VND`).
pub(super) fn short_vnd(value: i64) -> String {
    let sign = if value < 0 { "−" } else { "" };
    let abs = value.unsigned_abs();
    if abs >= 1_000_000_000 {
        format!("{sign}{:.2}B VND", abs as f64 / 1e9)
    } else if abs >= 10_000_000 {
        format!("{sign}{:.1}M VND", abs as f64 / 1e6)
    } else if abs >= 1_000_000 {
        format!("{sign}{:.2}M VND", abs as f64 / 1e6)
    } else {
        format!("{sign}{} VND", group_u64(abs))
    }
}

pub(super) fn group_i64(value: i64) -> String {
    if value < 0 {
        format!("−{}", group_u64(value.unsigned_abs()))
    } else {
        group_u64(value as u64)
    }
}

pub(super) fn group_u64(value: u64) -> String {
    let raw = value.to_string();
    let mut out = String::with_capacity(raw.len() + raw.len() / 3);
    for (i, ch) in raw.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out.chars().rev().collect()
}

pub(super) fn tone_i64(value: i64) -> u32 {
    if value < 0 {
        RED
    } else {
        MINT
    }
}

pub(super) fn tone_f64(value: f64) -> u32 {
    if value < 0.0 {
        RED
    } else {
        MINT
    }
}

pub(super) fn color(rgb: u32) -> u32 {
    0xff000000 | rgb
}
