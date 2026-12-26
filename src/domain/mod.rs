pub mod ledger;

pub use ledger::{Ledger, Position, Trade, WalletTx};

/// Single daily OHLC candlestick in exact integer VND.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Candle {
    pub open_vnd: i64,
    pub high_vnd: i64,
    pub low_vnd: i64,
    pub close_vnd: i64,
}

/// Default fictional gameplay conversion rate: 1 BuckMe USD = 1,000 VND
/// (so e.g. 44,200 VND = $44.20, 47,100 VND = $47.10).
pub const DEFAULT_VND_PER_USD: i64 = 1_000;
pub const MIN_VND_PER_USD: i64 = 100;
pub const MAX_VND_PER_USD: i64 = 1_000_000;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Stock {
    pub ticker: String,
    pub name: String,
    pub company_name: String,
    /// Verified closing price in VND. `None` marks the stock unavailable for trading.
    pub price_vnd: Option<i64>,
    pub reference_price_vnd: Option<i64>,
    pub change_pct: f64,
    pub price_date: String,
    pub currency: String,
    pub sector: String,
}

impl Stock {
    pub fn is_tradable(&self) -> bool {
        self.price_vnd.is_some_and(|p| p > 0)
    }

    pub fn valid_price_vnd(&self) -> Option<i64> {
        self.price_vnd.filter(|&p| p > 0)
    }
}
