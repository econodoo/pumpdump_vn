use crate::{
    domain::{Candle, Stock},
    providers::Market,
};
use std::collections::BTreeMap;

pub struct Feed {
    pub market: Market,
    pub stocks: Vec<Stock>,
    pub latest: BTreeMap<String, Stock>,
    pub market_closed: bool,
    pub price_date: String,
    pub active: bool,
    pub dirty: bool,
    pub session: u64,
    pub focus: String,
}

impl Default for Feed {
    fn default() -> Self {
        let mut feed = Self {
            market: Market::new(),
            stocks: Vec::new(),
            latest: BTreeMap::new(),
            market_closed: true,
            price_date: String::new(),
            active: false,
            dirty: true,
            session: 0,
            focus: String::new(),
        };
        feed.reload();
        feed
    }
}

impl Feed {
    pub fn with_market(market: Market) -> Self {
        let mut feed = Self {
            market,
            stocks: Vec::new(),
            latest: BTreeMap::new(),
            market_closed: true,
            price_date: String::new(),
            active: false,
            dirty: true,
            session: 0,
            focus: String::new(),
        };
        feed.reload();
        feed
    }

    /// Populate all stocks synchronously from the configured offline provider.
    pub fn reload(&mut self) {
        let rows = self.market.list();
        self.market_closed = self.market.is_market_closed();
        self.price_date = self.market.price_date().to_owned();
        self.latest.clear();
        for stock in &rows {
            self.latest.insert(stock.ticker.clone(), stock.clone());
        }
        self.stocks = rows;
        self.dirty = true;
    }

    pub fn quote(&self, ticker: &str) -> Option<Stock> {
        self.market.quote(ticker)
    }

    pub fn chart(&self, ticker: &str) -> Vec<i64> {
        self.market.chart(ticker)
    }

    pub fn candles(&self, ticker: &str) -> Vec<Candle> {
        self.market.candles(ticker)
    }

    pub fn visible(&mut self, show: bool) {
        if self.active == show {
            return;
        }
        diag!("phone visible={}", show as u8);
        self.session += 1;
        self.active = show;
        if show {
            self.reload();
        }
    }
}
