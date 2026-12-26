use super::Market;
use crate::domain::Candle;

impl Market {
    /// Returns closing prices in VND for sparklines.
    pub fn chart(&self, ticker: &str) -> Vec<i64> {
        self.provider.chart(ticker)
    }

    /// Returns verified daily OHLC candlesticks in VND.
    pub fn candles(&self, ticker: &str) -> Vec<Candle> {
        self.provider.candles(ticker)
    }
}
