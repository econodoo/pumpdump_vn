macro_rules! diag { ($($arg:tt)*) => { crate::diagnostics::event(format!($($arg)*)) } }

pub mod app;
pub mod diagnostics;
pub mod domain;
pub mod network;
pub mod platform;
pub mod providers;
pub mod storage;
#[cfg(windows)]
pub mod ui;

pub use app::feed::Feed;
pub use domain::{Ledger, Position, Stock, Trade, WalletTx, DEFAULT_VND_PER_USD};
pub use providers::vn30::{OfflineVn30Provider, VnStock, CURRENCY, MARKET_STATUS, PRICE_DATE};
pub use providers::{Market, StockProvider};

/// Virtual key constants matching Win32 VK_* codes so input logic and tests run cross-platform.
pub mod keys {
    pub const VK_BACK: u16 = 0x08;
    pub const VK_TAB: u16 = 0x09;
    pub const VK_RETURN: u16 = 0x0D;
    pub const VK_SPACE: u16 = 0x20;
    pub const VK_PRIOR: u16 = 0x21;
    pub const VK_LEFT: u16 = 0x25;
    pub const VK_UP: u16 = 0x26;
    pub const VK_RIGHT: u16 = 0x27;
    pub const VK_DOWN: u16 = 0x28;
    pub const VK_0: u16 = 0x30;
    pub const VK_9: u16 = 0x39;
    pub const VK_A: u16 = 0x41;
    pub const VK_R: u16 = 0x52;
    pub const VK_Z: u16 = 0x5A;
}

#[cfg(windows)]
pub fn now() -> u64 {
    unsafe { windows_sys::Win32::System::SystemInformation::GetTickCount64() }
}

#[cfg(not(windows))]
pub fn now() -> u64 {
    use std::sync::OnceLock;
    use std::time::Instant;
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_millis() as u64
}

pub fn data_dir() -> Option<std::path::PathBuf> {
    std::env::var_os("LOCALAPPDATA")
        .map(std::path::PathBuf::from)
        .filter(|p| p.is_absolute())
        .map(|p| p.join("VNStocks"))
}
