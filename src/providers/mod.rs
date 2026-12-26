pub mod catalog;
pub mod charts;
pub mod quotes;
pub mod vn30;
pub mod vn30_candles;

use crate::domain::{Candle, Stock};
use vn30::OfflineVn30Provider;

/// Provider abstraction for VN Stocks.
///
/// Version 0.1 uses `OfflineVn30Provider` with verified closing prices and zero network calls.
/// Future versions can implement `StockProvider` for live HOSE/VN30 feeds without altering
/// domain accounting, BuckMe transfers, or phone screens.
pub trait StockProvider: Send + Sync {
    fn list(&self) -> Vec<Stock>;
    fn quote(&self, ticker: &str) -> Option<Stock>;
    fn chart(&self, ticker: &str) -> Vec<i64>;
    fn candles(&self, ticker: &str) -> Vec<Candle>;
    fn is_market_closed(&self) -> bool;
    fn price_date(&self) -> &str;
}

pub struct Market {
    pub(super) provider: Box<dyn StockProvider>,
}

impl Default for Market {
    fn default() -> Self {
        Self::new()
    }
}

impl Market {
    pub fn new() -> Self {
        Self {
            provider: Box::new(OfflineVn30Provider::new()),
        }
    }

    pub fn with_provider(provider: Box<dyn StockProvider>) -> Self {
        Self { provider }
    }
}
