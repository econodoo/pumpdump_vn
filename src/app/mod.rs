mod amount;
pub mod feed;
mod navigation;
mod orders;
#[cfg(windows)]
pub(crate) mod runtime;
mod saves;
#[cfg(test)]
mod tests;

use crate::{
    domain::{Ledger, Stock, DEFAULT_VND_PER_USD},
    now,
    providers::{
        catalog::{matches_query, matches_sector_filter, SECTOR_FILTERS},
        Market,
    },
    Feed,
};
use std::path::PathBuf;

pub struct AmountEdit {
    pub value: i64,
    pub place: usize,
    typing: bool,
}

pub struct SearchEdit {
    pub query: String,
    pub letter: usize,
}

pub struct App {
    pub feed: Feed,
    pub wallet: Ledger,
    pub file: PathBuf,
    bridge: Option<crate::platform::vise::story::Bridge>,
    generation: u64,
    pub bank: Option<i64>,
    pub receipt: Option<(i64, u64)>,
    pub locked: bool,
    pub detail: bool,
    pub buy: bool,
    /// 0 = Market, 1 = Portfolio, 2 = Activity/Profile, 3 = Wallet
    pub tab: usize,
    pub index: usize,
    pub sector_filter: usize,
    pub search_query: String,
    pub search_editor: Option<SearchEdit>,
    /// Wallet percentage index (into PERCENTS)
    pub size: usize,
    pub exact: Option<i64>,
    pub editor: Option<AmountEdit>,
    pub profile_row: usize,
    /// Tab 2: false = Trade history, true = Quick orders
    pub presets: bool,
    /// Tab 3: false = Transfer panel, true = Wallet transaction history
    pub wallet_history_view: bool,
    pub deposit: bool,
    pub unsaved: bool,
    /// Configurable game exchange rate: 1 BuckMe USD = vnd_per_usd VND (default 25,000)
    pub vnd_per_usd: i64,
    /// Quick buy share preset index
    pub bid: usize,
    /// Quick sell % preset index
    pub ask: usize,
    /// Quick sell share preset index
    pub sell_shares: usize,
    /// Quick buy % preset index
    pub buy_percent: usize,
    pub percent_mode: Option<bool>,
    pub mode_focus: bool,
    pub notice: String,
    pub until: u64,
}

impl Default for App {
    fn default() -> Self {
        Self::with_market(Market::new())
    }
}

impl App {
    pub const SHARE_PRESETS: &'static [u64] = &[
        1, 5, 10, 25, 50, 100, 200, 500, 1_000, 5_000, 10_000, 25_000, 50_000,
    ];
    pub const PERCENTS: [i32; 4] = [10, 25, 50, 100];

    pub fn with_market(market: Market) -> Self {
        Self {
            feed: Feed::with_market(market),
            wallet: Ledger::default(),
            file: PathBuf::new(),
            locked: false,
            bridge: None,
            generation: 0,
            bank: None,
            receipt: None,
            detail: false,
            buy: true,
            tab: 0,
            index: 0,
            sector_filter: 0,
            search_query: String::new(),
            search_editor: None,
            size: 1,
            exact: None,
            editor: None,
            profile_row: 0,
            presets: false,
            wallet_history_view: false,
            deposit: true,
            unsaved: false,
            vnd_per_usd: DEFAULT_VND_PER_USD,
            bid: 2, // 10 shares
            ask: 3, // 100%
            sell_shares: 2, // 10 shares
            buy_percent: 1, // 25%
            percent_mode: None,
            mode_focus: false,
            notice: String::new(),
            until: 0,
        }
    }

    pub fn buy_share_preset(&self) -> u64 {
        Self::SHARE_PRESETS[self.bid]
    }

    pub fn sell_share_preset(&self) -> u64 {
        Self::SHARE_PRESETS[self.sell_shares]
    }

    pub fn percent(&self) -> bool {
        self.percent_mode.unwrap_or(self.tab == 1)
    }

    pub fn size_label(&self, buy: bool) -> String {
        if self.percent() {
            format!(
                "{}%",
                Self::PERCENTS[if buy { self.buy_percent } else { self.ask }]
            )
        } else {
            let shares = if buy {
                self.buy_share_preset()
            } else {
                self.sell_share_preset()
            };
            if shares == 1 {
                "1 sh".to_owned()
            } else {
                format!("{shares} sh")
            }
        }
    }

    pub fn wallet_percent(&self) -> i64 {
        i64::from(Self::PERCENTS[self.size])
    }

    pub fn sector_label(&self) -> &'static str {
        SECTOR_FILTERS
            .get(self.sector_filter)
            .copied()
            .unwrap_or("All")
    }

    pub fn active_search(&self) -> &str {
        self.search_editor
            .as_ref()
            .map_or(self.search_query.as_str(), |e| e.query.as_str())
    }

    pub fn say(&mut self, message: impl Into<String>) {
        self.notice = message.into();
        self.until = now() + 5500;
    }

    pub fn items(&self) -> Vec<Stock> {
        if self.tab == 0 {
            let query = self.active_search();
            return self
                .feed
                .stocks
                .iter()
                .filter(|s| matches_sector_filter(s, self.sector_filter) && matches_query(s, query))
                .cloned()
                .collect();
        }
        self.wallet
            .positions
            .keys()
            .map(|ticker| {
                self.feed
                    .latest
                    .get(ticker)
                    .cloned()
                    .unwrap_or_else(|| Stock {
                        ticker: ticker.clone(),
                        name: ticker.clone(),
                        company_name: ticker.clone(),
                        price_vnd: None,
                        reference_price_vnd: None,
                        change_pct: 0.0,
                        price_date: self.feed.price_date.clone(),
                        currency: "VND".into(),
                        sector: String::new(),
                    })
            })
            .collect()
    }

    pub fn visible(&mut self, show: bool) {
        if !show {
            self.editor = None;
            self.search_editor = None;
        }
        if show && !self.feed.active {
            self.profile_row = 0;
        }
        self.feed.visible(show);
    }

    pub fn available(&self) -> bool {
        !self.locked
    }

    pub fn total_portfolio_value_vnd(&self) -> i64 {
        self.wallet.total_portfolio_value_vnd(&self.feed.latest)
    }

    pub fn holdings_value_vnd(&self) -> i64 {
        self.wallet.holdings_value_vnd(&self.feed.latest)
    }

    pub fn unrealized_pnl_vnd(&self) -> i64 {
        self.wallet.unrealized_pnl_vnd(&self.feed.latest)
    }
}

pub(super) fn cycle(index: usize, delta: isize, count: usize) -> usize {
    if count == 0 {
        return 0;
    }
    (index as isize + delta).rem_euclid(count as isize) as usize
}
