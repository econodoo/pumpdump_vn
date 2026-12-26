use super::Market;
use crate::domain::Stock;

impl Market {
    pub fn list(&self) -> Vec<Stock> {
        self.provider.list()
    }

    pub fn quote(&self, ticker: &str) -> Option<Stock> {
        self.provider.quote(ticker)
    }

    pub fn is_market_closed(&self) -> bool {
        self.provider.is_market_closed()
    }

    pub fn price_date(&self) -> &str {
        self.provider.price_date()
    }
}
