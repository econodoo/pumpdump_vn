use super::App;
use crate::domain::ledger::unix_time;

impl App {
    /// Execute a Buy or Sell order immediately offline against the verified closing price.
    pub fn execute_order(&mut self) -> bool {
        if !self.available() {
            self.say("Story account unavailable");
            return false;
        }
        let Some(stock) = self.feed.quote(&self.feed.focus) else {
            self.say("Stock unavailable");
            return false;
        };
        let Some(price_vnd) = stock.valid_price_vnd() else {
            self.say("Unavailable for trading");
            return false;
        };

        let shares = if self.buy {
            if self.percent() {
                let pct = i128::from(Self::PERCENTS[self.buy_percent]);
                let budget = (self.wallet.cash_vnd.max(0) as i128 * pct) / 100;
                let qty = (budget / price_vnd as i128) as u64;
                if qty == 0 {
                    self.say("Insufficient VND — deposit in Wallet");
                    return false;
                }
                qty
            } else {
                let qty = self.buy_share_preset();
                let cost = i64::try_from(qty as i128 * price_vnd as i128).unwrap_or(i64::MAX);
                if self.wallet.cash_vnd < cost {
                    self.say("Insufficient VND — deposit in Wallet");
                    return false;
                }
                qty
            }
        } else {
            let Some(pos) = self.wallet.positions.get(&stock.ticker) else {
                self.say("No shares owned");
                return false;
            };
            if self.percent() {
                let pct = Self::PERCENTS[self.ask] as u64;
                let qty = if pct >= 100 {
                    pos.shares
                } else {
                    (pos.shares * pct / 100).max(1)
                };
                qty.min(pos.shares)
            } else {
                let qty = self.sell_share_preset();
                if qty > pos.shares {
                    self.say("Not enough shares owned");
                    return false;
                }
                qty
            }
        };

        let mut candidate = self.wallet.clone();
        let time = unix_time();
        let ok = if self.buy {
            candidate.buy_shares(&stock, shares, time)
        } else {
            candidate.sell_shares(&stock, shares, time)
        };
        if !ok {
            self.say(if self.buy {
                "Insufficient VND — deposit in Wallet"
            } else {
                "Unable to sell shares"
            });
            return false;
        }

        if self.publish(candidate, None) {
            let verb = if self.buy { "Bought" } else { "Sold" };
            diag!("order.filled side={verb} ticker={} shares={shares} price={price_vnd}", stock.ticker);
            self.say(format!("{verb} {shares} {}", stock.ticker));
            true
        } else {
            false
        }
    }
}
