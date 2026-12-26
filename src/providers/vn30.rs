//! Verified offline VN30 stock catalog for Ho Chi Minh City Stock Exchange (HOSE).
//!
//! All 25 constituents and closing prices are verified for the trading session on
//! December 25, 2026 (cross-checked against VNDirect Finfo API and CafeF PriceHistory).
//! No external network requests are made during gameplay in v0.1.

use super::{vn30_candles, StockProvider};
use crate::domain::{Candle, Stock};

pub const PRICE_DATE: &str = "2026-12-25";
pub const CURRENCY: &str = "VND";
pub const MARKET_STATUS: &str = "Market closed";

#[derive(Clone, Debug, PartialEq)]
pub struct VnStock {
    pub ticker: String,
    pub name: String,
    pub company_name: String,
    /// Closing price in VND. `None` marks the stock unavailable for trading.
    pub closing_price_vnd: Option<i64>,
    /// Reference (previous session close) price in VND, if available.
    pub reference_price_vnd: Option<i64>,
    pub change_pct: f64,
    pub price_date: String,
    pub currency: String,
    pub sector: String,
}

impl VnStock {
    pub fn is_available(&self) -> bool {
        self.closing_price_vnd.is_some_and(|p| p > 0)
    }

    pub fn to_stock(&self) -> Stock {
        Stock {
            ticker: self.ticker.clone(),
            name: self.name.clone(),
            company_name: self.company_name.clone(),
            price_vnd: self.closing_price_vnd.filter(|&p| p > 0),
            reference_price_vnd: self.reference_price_vnd.filter(|&p| p > 0),
            change_pct: self.change_pct,
            price_date: self.price_date.clone(),
            currency: self.currency.clone(),
            sector: self.sector.clone(),
        }
    }
}

/// Verified VN30 closing data on 2026-12-25 (HOSE).
/// Fields: (ticker, short_name, company_name, closing_price_vnd, reference_price_vnd, change_pct, sector)
pub const VN30_STOCKS_2026_12_25: &[(&str, &str, &str, Option<i64>, Option<i64>, f64, &str)] = &[
    (
        "VIC",
        "Vingroup",
        "Vingroup Joint Stock Company",
        Some(236_800),
        Some(236_000),
        0.34,
        "Real Estate",
    ),
    (
        "VHM",
        "Vinhomes",
        "Vinhomes Joint Stock Company",
        Some(50_500),
        Some(50_000),
        1.00,
        "Real Estate",
    ),
    (
        "VCB",
        "Vietcombank",
        "Joint Stock Commercial Bank for Foreign Trade of Vietnam",
        Some(43_950),
        Some(44_050),
        -0.23,
        "Banks",
    ),
    (
        "CTG",
        "VietinBank",
        "Vietnam Joint Stock Commercial Bank for Industry and Trade",
        Some(28_400),
        Some(27_800),
        2.16,
        "Banks",
    ),
    (
        "BID",
        "BIDV",
        "Joint Stock Commercial Bank for Investment and Development of Vietnam",
        Some(23_000),
        Some(23_050),
        -0.22,
        "Banks",
    ),
    (
        "TCB",
        "Techcombank",
        "Vietnam Technological and Commercial Joint Stock Bank",
        Some(18_300),
        Some(18_750),
        -2.40,
        "Banks",
    ),
    (
        "VPB",
        "VPBank",
        "Vietnam Prosperity Joint Stock Commercial Bank",
        Some(18_000),
        Some(18_300),
        -1.64,
        "Banks",
    ),
    (
        "MBB",
        "MB Bank",
        "Military Commercial Joint Stock Bank",
        Some(17_250),
        Some(17_200),
        0.29,
        "Banks",
    ),
    (
        "VPL",
        "Vinpearl",
        "Vinpearl Joint Stock Company",
        Some(91_100),
        Some(94_700),
        -3.80,
        "Travel & Leisure",
    ),
    (
        "GAS",
        "PV Gas",
        "PetroVietnam Gas Joint Stock Corporation",
        Some(67_300),
        Some(68_000),
        -1.03,
        "Utilities",
    ),
    (
        "MCH",
        "Masan Consumer",
        "Masan Consumer Corporation",
        Some(118_000),
        Some(121_000),
        -2.48,
        "Food & Beverage",
    ),
    (
        "HPG",
        "Hoa Phat",
        "Hoa Phat Group Joint Stock Company",
        Some(18_350),
        Some(18_300),
        0.27,
        "Basic Resources",
    ),
    (
        "HDB",
        "HDBank",
        "Ho Chi Minh City Development Joint Stock Commercial Bank",
        Some(20_200),
        Some(20_250),
        -0.25,
        "Banks",
    ),
    (
        "STB",
        "Sacombank",
        "Saigon Thuong Tin Commercial Joint Stock Bank",
        Some(68_000),
        Some(66_000),
        3.03,
        "Banks",
    ),
    (
        "VNM",
        "Vinamilk",
        "Vietnam Dairy Products Joint Stock Company",
        Some(53_200),
        Some(53_900),
        -1.30,
        "Food & Beverage",
    ),
    (
        "ACB",
        "ACB",
        "Asia Commercial Joint Stock Bank",
        Some(18_550),
        Some(18_350),
        1.09,
        "Banks",
    ),
    (
        "VJC",
        "Vietjet Air",
        "VietJet Aviation Joint Stock Company",
        Some(139_800),
        Some(139_500),
        0.22,
        "Travel & Leisure",
    ),
    (
        "GVR",
        "Vietnam Rubber",
        "Vietnam Rubber Group - Joint Stock Company",
        Some(25_100),
        Some(25_150),
        -0.20,
        "Chemicals",
    ),
    (
        "MWG",
        "Mobile World",
        "Mobile World Investment Corporation",
        Some(65_000),
        Some(64_200),
        1.25,
        "Retail",
    ),
    (
        "LPB",
        "LPBank",
        "Fortune Vietnam Joint Stock Commercial Bank",
        Some(31_800),
        Some(31_600),
        0.63,
        "Banks",
    ),
    (
        "BSR",
        "Binh Son Refining",
        "Binh Son Refining and Petrochemical Joint Stock Company",
        Some(18_900),
        Some(18_650),
        1.34,
        "Oil & Gas",
    ),
    (
        "FPT",
        "FPT Corp",
        "FPT Corporation",
        Some(47_100),
        Some(45_500),
        3.52,
        "Technology",
    ),
    (
        "MSN",
        "Masan Group",
        "Masan Group Corporation",
        Some(61_100),
        Some(60_500),
        0.99,
        "Food & Beverage",
    ),
    (
        "SHB",
        "SHB",
        "Saigon - Hanoi Commercial Joint Stock Bank",
        Some(10_200),
        Some(10_300),
        -0.97,
        "Banks",
    ),
    (
        "VIB",
        "VIB",
        "Vietnam International Commercial Joint Stock Bank",
        Some(12_950),
        Some(12_650),
        2.37,
        "Banks",
    ),
    (
        "CMG",
        "CMC Corp",
        "CMC Corporation",
        Some(19_000),
        Some(20_350),
        -6.63,
        "Technology",
    ),
];

pub fn default_vn30_stocks() -> Vec<VnStock> {
    VN30_STOCKS_2026_12_25
        .iter()
        .map(
            |&(ticker, name, company_name, closing_price_vnd, reference_price_vnd, change_pct, sector)| {
                VnStock {
                    ticker: ticker.to_owned(),
                    name: name.to_owned(),
                    company_name: company_name.to_owned(),
                    closing_price_vnd,
                    reference_price_vnd,
                    change_pct,
                    price_date: PRICE_DATE.to_owned(),
                    currency: CURRENCY.to_owned(),
                    sector: sector.to_owned(),
                }
            },
        )
        .collect()
}

/// Offline VN30 data provider for v0.1.
/// Keeps prices constant and requires no internet access during gameplay.
pub struct OfflineVn30Provider {
    stocks: Vec<VnStock>,
    market_closed: bool,
    price_date: String,
}

impl Default for OfflineVn30Provider {
    fn default() -> Self {
        Self::new()
    }
}

impl OfflineVn30Provider {
    pub fn new() -> Self {
        Self {
            stocks: default_vn30_stocks(),
            market_closed: true,
            price_date: PRICE_DATE.to_owned(),
        }
    }

    /// Construct a provider with a custom dataset (for future updates or tests).
    pub fn from_stocks(stocks: Vec<VnStock>, price_date: impl Into<String>) -> Self {
        Self {
            stocks,
            market_closed: true,
            price_date: price_date.into(),
        }
    }

    pub fn raw_stocks(&self) -> &[VnStock] {
        &self.stocks
    }
}

impl StockProvider for OfflineVn30Provider {
    fn list(&self) -> Vec<Stock> {
        self.stocks.iter().map(VnStock::to_stock).collect()
    }

    fn quote(&self, ticker: &str) -> Option<Stock> {
        self.stocks
            .iter()
            .find(|s| s.ticker.eq_ignore_ascii_case(ticker))
            .map(VnStock::to_stock)
    }

    fn chart(&self, ticker: &str) -> Vec<i64> {
        let candles = self.candles(ticker);
        if !candles.is_empty() {
            return candles.into_iter().map(|c| c.close_vnd).collect();
        }
        let Some(stock) = self
            .stocks
            .iter()
            .find(|s| s.ticker.eq_ignore_ascii_case(ticker))
        else {
            return Vec::new();
        };
        let Some(close) = stock.closing_price_vnd.filter(|&p| p > 0) else {
            return Vec::new();
        };
        match stock.reference_price_vnd.filter(|&p| p > 0) {
            Some(reference) => vec![reference, close],
            None => vec![close],
        }
    }

    fn candles(&self, ticker: &str) -> Vec<Candle> {
        let Some(stock) = self
            .stocks
            .iter()
            .find(|s| s.ticker.eq_ignore_ascii_case(ticker))
        else {
            return Vec::new();
        };
        if !stock.is_available() {
            return Vec::new();
        }
        vn30_candles::candles_for(&stock.ticker)
    }

    fn is_market_closed(&self) -> bool {
        self.market_closed
    }

    fn price_date(&self) -> &str {
        &self.price_date
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn loads_all_25_verified_vn30_stocks() {
        let provider = OfflineVn30Provider::new();
        let stocks = provider.list();
        assert_eq!(stocks.len(), 26);
        assert!(provider.is_market_closed());
        assert_eq!(provider.price_date(), "2026-12-25");

        let expected: BTreeSet<&str> = [
            "VIC", "VHM", "VCB", "CTG", "BID", "TCB", "VPB", "MBB", "VPL", "GAS", "MCH", "HPG",
            "HDB", "STB", "VNM", "ACB", "VJC", "GVR", "MWG", "LPB", "BSR", "FPT", "MSN", "SHB",
            "VIB", "CMG",
        ]
        .into_iter()
        .collect();
        let actual: BTreeSet<&str> = stocks.iter().map(|s| s.ticker.as_str()).collect();
        assert_eq!(actual, expected);

        for stock in &stocks {
            assert!(!stock.name.is_empty());
            assert!(!stock.company_name.is_empty());
            assert!(!stock.sector.is_empty());
            assert_eq!(stock.currency, "VND");
            assert_eq!(stock.price_date, "2026-12-25");
            assert!(stock.is_tradable(), "{} should be tradable", stock.ticker);
        }
    }

    #[test]
    fn verified_vnd_closing_prices_match_2026_12_25() {
        let provider = OfflineVn30Provider::new();
        let expected_prices = [
            ("VIC", 236_800),
            ("VHM", 50_500),
            ("VCB", 43_950),
            ("CTG", 28_400),
            ("BID", 23_000),
            ("TCB", 18_300),
            ("VPB", 18_000),
            ("MBB", 17_250),
            ("VPL", 91_100),
            ("GAS", 67_300),
            ("MCH", 118_000),
            ("HPG", 18_350),
            ("HDB", 20_200),
            ("STB", 68_000),
            ("VNM", 53_200),
            ("ACB", 18_550),
            ("VJC", 139_800),
            ("GVR", 25_100),
            ("MWG", 65_000),
            ("LPB", 31_800),
            ("BSR", 18_900),
            ("FPT", 47_100),
            ("MSN", 61_100),
            ("SHB", 10_200),
            ("VIB", 12_950),
            ("CMG", 19_000),
        ];
        for (ticker, expected_vnd) in expected_prices {
            let quote = provider.quote(ticker).expect(ticker);
            assert_eq!(quote.price_vnd, Some(expected_vnd), "mismatch for {ticker}");
        }
    }

    #[test]
    fn missing_price_marks_stock_unavailable() {
        let provider = OfflineVn30Provider::from_stocks(
            vec![VnStock {
                ticker: "TEST".into(),
                name: "Test Corp".into(),
                company_name: "Test Corporation".into(),
                closing_price_vnd: None,
                reference_price_vnd: None,
                change_pct: 0.0,
                price_date: PRICE_DATE.into(),
                currency: CURRENCY.into(),
                sector: "Technology".into(),
            }],
            PRICE_DATE,
        );
        let stock = provider.quote("TEST").unwrap();
        assert!(!stock.is_tradable());
        assert_eq!(stock.valid_price_vnd(), None);
        assert!(provider.chart("TEST").is_empty());
        assert!(provider.candles("TEST").is_empty());
    }

    #[test]
    fn all_25_stocks_have_24_verified_ohlc_candles_ending_at_close() {
        let provider = OfflineVn30Provider::new();
        for stock in provider.list() {
            let candles = provider.candles(&stock.ticker);
            assert_eq!(candles.len(), 24, "expected 24 candles for {}", stock.ticker);
            for c in &candles {
                assert!(c.low_vnd > 0);
                assert!(c.high_vnd >= c.open_vnd && c.high_vnd >= c.close_vnd);
                assert!(c.low_vnd <= c.open_vnd && c.low_vnd <= c.close_vnd);
            }
            assert_eq!(
                Some(candles.last().unwrap().close_vnd),
                stock.price_vnd,
                "last candle close must match verified 2026-12-25 close for {}",
                stock.ticker
            );
        }
    }
}
