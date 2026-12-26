use super::Stock;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

const HISTORY_LIMIT: usize = 500;
const WALLET_HISTORY_LIMIT: usize = 200;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Position {
    pub ticker: String,
    pub shares: u64,
    pub cost_vnd: i64,
}

impl Position {
    pub fn avg_cost_vnd(&self) -> i64 {
        if self.shares == 0 {
            0
        } else {
            (self.cost_vnd as i128 / self.shares as i128) as i64
        }
    }

    pub fn market_value_vnd(&self, price_vnd: i64) -> Option<i64> {
        if price_vnd <= 0 {
            return None;
        }
        i64::try_from(self.shares as i128 * price_vnd as i128).ok()
    }

    pub fn unrealized_pnl_vnd(&self, price_vnd: i64) -> Option<i64> {
        let value = self.market_value_vnd(price_vnd)?;
        value.checked_sub(self.cost_vnd)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Trade {
    pub ticker: String,
    pub buy: bool,
    pub shares: u64,
    pub price_vnd: i64,
    pub total_vnd: i64,
    pub pnl_vnd: i64,
    pub time: u64,
}

impl Trade {
    fn valid(&self) -> bool {
        let expected_total = i64::try_from(self.shares as i128 * self.price_vnd as i128).ok();
        !self.ticker.is_empty()
            && self.shares > 0
            && self.price_vnd > 0
            && expected_total == Some(self.total_vnd)
            && self.pnl_vnd <= self.total_vnd
            && (!self.buy || self.pnl_vnd == 0)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct WalletTx {
    pub deposit: bool,
    pub usd: i64,
    pub vnd: i64,
    pub rate: i64,
    pub time: u64,
}

impl WalletTx {
    fn valid(&self) -> bool {
        self.usd > 0
            && self.rate > 0
            && self.usd.checked_mul(self.rate) == Some(self.vnd)
            && self.vnd > 0
    }
}

#[derive(Clone, Debug, Default, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Ledger {
    pub cash_vnd: i64,
    pub realized_pnl_vnd: i64,
    pub positions: BTreeMap<String, Position>,
    pub history: Vec<Trade>,
    pub wallet_history: Vec<WalletTx>,
}

pub fn unix_time() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

impl Ledger {
    /// Pre-seeded VIFC crash portfolio ($500,000 original investment across FPT, CMG, and VIC):
    /// - FPT: 2,400 sh @ $104.70 ($251,280 invested -> $113,040 now, -55.0%)
    /// - CMG: 4,000 sh @ $32.18  ($128,720 invested -> $76,000 now,  -41.0%)
    /// - VIC:   320 sh @ $375.00 ($120,000 invested -> $75,776 now,  -36.9%)
    /// Total invested: $500,000.00 -> ~$264,816.00 (-47.0% unrealized crash).
    pub fn demo_crash_portfolio() -> Self {
        let mut ledger = Self::default();
        let t0 = unix_time().saturating_sub(86_400 * 14);
        let _ = ledger.deposit_from_buckme(500_000, crate::domain::DEFAULT_VND_PER_USD, t0);

        let entries = [
            ("FPT", 2_400u64, 104_700i64, t0 + 300),
            ("CMG", 4_000u64, 32_180i64, t0 + 600),
            ("VIC", 320u64, 375_000i64, t0 + 900),
        ];
        for (ticker, shares, entry_price_vnd, ts) in entries {
            let entry_stock = Stock {
                ticker: ticker.to_owned(),
                name: ticker.to_owned(),
                company_name: ticker.to_owned(),
                price_vnd: Some(entry_price_vnd),
                reference_price_vnd: Some(entry_price_vnd),
                change_pct: 0.0,
                price_date: "2026-12-12".to_owned(),
                currency: "VND".to_owned(),
                sector: String::new(),
            };
            let _ = ledger.buy_shares(&entry_stock, shares, ts);
        }
        ledger
    }

    /// Convert BuckMe USD into VND at the configured simulation rate.
    /// Exact integer multiplication guarantees zero rounding drift.
    pub fn deposit_from_buckme(&mut self, usd: i64, vnd_per_usd: i64, time: u64) -> Option<i64> {
        if usd <= 0 || vnd_per_usd <= 0 {
            return None;
        }
        let vnd = usd.checked_mul(vnd_per_usd)?;
        let next_cash = self.cash_vnd.checked_add(vnd)?;
        self.cash_vnd = next_cash;
        self.record_wallet_tx(WalletTx {
            deposit: true,
            usd,
            vnd,
            rate: vnd_per_usd,
            time,
        });
        Some(vnd)
    }

    /// Maximum whole BuckMe USD withdrawable without rounding up.
    pub fn max_withdrawable_usd(&self, vnd_per_usd: i64) -> i64 {
        if self.cash_vnd <= 0 || vnd_per_usd <= 0 {
            return 0;
        }
        self.cash_vnd / vnd_per_usd
    }

    /// Convert VND back into whole BuckMe USD. Always requires exact `usd * vnd_per_usd` VND
    /// so leftover fractional-dollar VND cannot create free money.
    pub fn withdraw_to_buckme(&mut self, usd: i64, vnd_per_usd: i64, time: u64) -> Option<i64> {
        if usd <= 0 || vnd_per_usd <= 0 {
            return None;
        }
        let required_vnd = usd.checked_mul(vnd_per_usd)?;
        if self.cash_vnd < required_vnd {
            return None;
        }
        self.cash_vnd -= required_vnd;
        self.record_wallet_tx(WalletTx {
            deposit: false,
            usd,
            vnd: required_vnd,
            rate: vnd_per_usd,
            time,
        });
        Some(required_vnd)
    }

    pub fn max_affordable_shares(&self, price_vnd: i64) -> u64 {
        if self.cash_vnd <= 0 || price_vnd <= 0 {
            return 0;
        }
        (self.cash_vnd / price_vnd) as u64
    }

    fn record_trade(&mut self, trade: Trade) {
        if self.history.len() == HISTORY_LIMIT {
            self.history.remove(0);
        }
        self.realized_pnl_vnd = self.realized_pnl_vnd.saturating_add(trade.pnl_vnd);
        self.history.push(trade);
    }

    fn record_wallet_tx(&mut self, tx: WalletTx) {
        if self.wallet_history.len() == WALLET_HISTORY_LIMIT {
            self.wallet_history.remove(0);
        }
        self.wallet_history.push(tx);
    }

    /// Buy whole shares at the verified VND closing price.
    /// Rejects unavailable stocks, zero shares, overflow, or insufficient funds.
    pub fn buy_shares(&mut self, stock: &Stock, shares: u64, time: u64) -> bool {
        let Some(price_vnd) = stock.valid_price_vnd() else {
            return false;
        };
        if stock.ticker.is_empty() || shares == 0 {
            return false;
        }
        let Ok(cost_vnd) = i64::try_from(shares as i128 * price_vnd as i128) else {
            return false;
        };
        if cost_vnd <= 0 || self.cash_vnd < cost_vnd {
            return false;
        }
        if let Some(pos) = self.positions.get_mut(&stock.ticker) {
            let Some(next_shares) = pos.shares.checked_add(shares) else {
                return false;
            };
            let Some(next_cost) = pos.cost_vnd.checked_add(cost_vnd) else {
                return false;
            };
            pos.shares = next_shares;
            pos.cost_vnd = next_cost;
        } else {
            self.positions.insert(
                stock.ticker.clone(),
                Position {
                    ticker: stock.ticker.clone(),
                    shares,
                    cost_vnd,
                },
            );
        }
        self.cash_vnd -= cost_vnd;
        self.record_trade(Trade {
            ticker: stock.ticker.clone(),
            buy: true,
            shares,
            price_vnd,
            total_vnd: cost_vnd,
            pnl_vnd: 0,
            time,
        });
        true
    }

    /// Sell whole shares at the verified VND closing price.
    /// Allocates cost basis proportionally with exact integer conservation (`sold_cost + remaining_cost == cost_vnd`).
    pub fn sell_shares(&mut self, stock: &Stock, shares: u64, time: u64) -> bool {
        let Some(price_vnd) = stock.valid_price_vnd() else {
            return false;
        };
        if stock.ticker.is_empty() || shares == 0 {
            return false;
        }
        let Some(pos) = self.positions.get(&stock.ticker) else {
            return false;
        };
        if shares > pos.shares {
            return false;
        }
        let Ok(proceeds_vnd) = i64::try_from(shares as i128 * price_vnd as i128) else {
            return false;
        };
        let Some(next_cash) = self.cash_vnd.checked_add(proceeds_vnd) else {
            return false;
        };

        let sold_cost_vnd = if shares == pos.shares {
            pos.cost_vnd
        } else {
            (pos.cost_vnd as i128 * shares as i128 / pos.shares as i128) as i64
        };
        let remaining_cost_vnd = pos.cost_vnd - sold_cost_vnd;
        let remaining_shares = pos.shares - shares;
        let Some(pnl_vnd) = proceeds_vnd.checked_sub(sold_cost_vnd) else {
            return false;
        };
        if self.realized_pnl_vnd.checked_add(pnl_vnd).is_none() {
            return false;
        }

        if remaining_shares == 0 {
            self.positions.remove(&stock.ticker);
        } else if let Some(pos) = self.positions.get_mut(&stock.ticker) {
            pos.shares = remaining_shares;
            pos.cost_vnd = remaining_cost_vnd;
        }

        self.cash_vnd = next_cash;
        self.record_trade(Trade {
            ticker: stock.ticker.clone(),
            buy: false,
            shares,
            price_vnd,
            total_vnd: proceeds_vnd,
            pnl_vnd,
            time,
        });
        true
    }

    /// Total market value of all held shares in VND.
    /// If a stock's price is unavailable, falls back to 0 (never invents a price).
    pub fn holdings_value_vnd(&self, stocks: &BTreeMap<String, Stock>) -> i64 {
        let mut total: i128 = 0;
        for (ticker, pos) in &self.positions {
            if let Some(price) = stocks.get(ticker).and_then(Stock::valid_price_vnd) {
                total += pos.shares as i128 * price as i128;
            }
        }
        i64::try_from(total).unwrap_or(i64::MAX)
    }

    /// Total cost basis of all currently held shares in VND.
    pub fn holdings_cost_vnd(&self) -> i64 {
        let total: i128 = self.positions.values().map(|p| p.cost_vnd as i128).sum();
        i64::try_from(total).unwrap_or(i64::MAX)
    }

    /// Total portfolio value = Available cash + Market value of held shares (in VND).
    pub fn total_portfolio_value_vnd(&self, stocks: &BTreeMap<String, Stock>) -> i64 {
        self.cash_vnd.saturating_add(self.holdings_value_vnd(stocks))
    }

    /// Unrealized P&L across all priced positions (in VND).
    pub fn unrealized_pnl_vnd(&self, stocks: &BTreeMap<String, Stock>) -> i64 {
        let mut pnl: i128 = 0;
        for (ticker, pos) in &self.positions {
            if let Some(price) = stocks.get(ticker).and_then(Stock::valid_price_vnd) {
                pnl += pos.shares as i128 * price as i128 - pos.cost_vnd as i128;
            }
        }
        i64::try_from(pnl).unwrap_or(0)
    }

    pub fn from_json(data: &Value) -> Option<Self> {
        let cash_vnd = data.get("cashVnd")?.as_i64()?;
        if cash_vnd < 0 {
            return None;
        }
        let realized_pnl_vnd = data.get("realizedPnlVnd")?.as_i64()?;
        let holdings = data.get("positions")?.as_object()?;
        let mut positions = BTreeMap::new();
        for (ticker, value) in holdings {
            let pos_ticker = value.get("ticker")?.as_str()?;
            let shares = value.get("shares")?.as_u64()?;
            let cost_vnd = value.get("costVnd")?.as_i64()?;
            if ticker.is_empty() || pos_ticker != ticker || shares == 0 || cost_vnd < 0 {
                return None;
            }
            positions.insert(
                ticker.clone(),
                Position {
                    ticker: pos_ticker.to_owned(),
                    shares,
                    cost_vnd,
                },
            );
        }

        let history_val = data.get("history")?;
        if history_val.as_array()?.len() > HISTORY_LIMIT {
            return None;
        }
        let history: Vec<Trade> = serde_json::from_value(history_val.clone()).ok()?;
        if !history.iter().all(Trade::valid) {
            return None;
        }

        let wallet_history = match data.get("walletHistory") {
            None => Vec::new(),
            Some(val) => {
                if val.as_array()?.len() > WALLET_HISTORY_LIMIT {
                    return None;
                }
                let txs: Vec<WalletTx> = serde_json::from_value(val.clone()).ok()?;
                if !txs.iter().all(WalletTx::valid) {
                    return None;
                }
                txs
            }
        };

        Some(Self {
            cash_vnd,
            realized_pnl_vnd,
            positions,
            history,
            wallet_history,
        })
    }
}

#[cfg(test)]
mod tests;
