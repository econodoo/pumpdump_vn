use super::{cycle, App};
use crate::domain::ledger::unix_time;
use crate::keys::{
    VK_DOWN, VK_LEFT, VK_PRIOR, VK_R, VK_RETURN, VK_RIGHT, VK_SPACE, VK_TAB, VK_UP,
};
use crate::now;
use crate::providers::catalog::SECTOR_FILTERS;

impl App {
    fn set_preset(&mut self, delta: isize) {
        let (index, count) = match (self.percent(), self.buy) {
            (false, true) => (&mut self.bid, Self::SHARE_PRESETS.len()),
            (false, false) => (&mut self.sell_shares, Self::SHARE_PRESETS.len()),
            (true, true) => (&mut self.buy_percent, Self::PERCENTS.len()),
            (true, false) => (&mut self.ask, Self::PERCENTS.len()),
        };
        *index = cycle(*index, delta, count);
        self.persist_presets();
    }

    pub fn key(&mut self, key: u16) {
        if self.editor.is_some() {
            self.edit_key(key);
            return;
        }
        if self.search_editor.is_some() {
            self.search_key(key);
            return;
        }

        // Toggle Shares vs % mode on Stock Details or Quick Orders
        if (self.detail && self.mode_focus && key == VK_RETURN)
            || (key == VK_SPACE && (self.detail || (self.tab == 2 && self.presets)))
        {
            self.percent_mode = Some(!self.percent());
            self.persist_presets();
            return;
        }

        // Wallet exact USD editor shortcut (Space / Y)
        if self.tab == 3 && !self.wallet_history_view && key == VK_SPACE {
            if self.exact.take().is_none() {
                self.edit_amount();
            } else {
                self.profile_row = 2;
                self.until = 0;
            }
            return;
        }

        // Market search shortcut (Space / Y)
        if self.tab == 0 && !self.detail && key == VK_SPACE {
            self.open_search();
            return;
        }

        // Sector filter cycling on Market (Tab / RB / LB)
        if matches!(key, VK_TAB | VK_PRIOR) {
            if self.tab == 0 && !self.detail {
                self.sector_filter = cycle(
                    self.sector_filter,
                    if key == VK_TAB { 1 } else { -1 },
                    SECTOR_FILTERS.len(),
                );
                self.index = 0;
                self.until = 0;
            } else if self.tab == 3 && !self.detail {
                self.wallet_history_view = !self.wallet_history_view;
                self.profile_row = 0;
                self.until = 0;
            }
            return;
        }

        // Back / Close
        if key == VK_R {
            if self.detail {
                self.detail = false;
                self.feed.focus.clear();
            } else if self.tab == 0 && (!self.search_query.is_empty() || self.sector_filter != 0) {
                self.search_query.clear();
                self.sector_filter = 0;
                self.index = 0;
            } else {
                self.visible(false);
            }
            return;
        }

        let x = isize::from(key == VK_RIGHT) - isize::from(key == VK_LEFT);
        let y = isize::from(key == VK_DOWN) - isize::from(key == VK_UP);

        // Top-level tab switching
        if !self.detail && x != 0 {
            self.tab = cycle(self.tab, x, 4);
            self.index = 0;
            self.profile_row = 0;
            self.until = 0;
            return;
        }

        if self.detail {
            if x != 0 {
                let current = if self.mode_focus {
                    0
                } else if self.buy {
                    1
                } else {
                    2
                };
                let next = cycle(current, x, 3);
                self.mode_focus = next == 0;
                self.buy = next == 1;
            }
            if y != 0 && !self.mode_focus {
                self.set_preset(y);
            }
            if key == VK_RETURN {
                self.execute_order();
            }
        } else if self.tab < 2 {
            let rows = self.items();
            self.index = self
                .index
                .saturating_add_signed(y)
                .min(rows.len().saturating_sub(1));
            if let Some(stock) = rows.get(self.index).filter(|_| key == VK_RETURN) {
                self.feed.focus.clone_from(&stock.ticker);
                self.detail = true;
                self.mode_focus = false;
                self.buy = self.tab == 0;
                self.until = 0;
            }
        } else if self.tab == 2 {
            let count = if self.presets {
                3
            } else {
                self.wallet.history.len() + 1
            };
            self.profile_row = cycle(self.profile_row, y, count);
            if key == VK_RETURN {
                self.select_activity();
            }
        } else {
            let count = if self.wallet_history_view {
                self.wallet.wallet_history.len() + 1
            } else {
                4
            };
            self.profile_row = cycle(self.profile_row, y, count);
            if key == VK_RETURN {
                self.select_wallet();
            }
        }
    }

    fn select_activity(&mut self) {
        if self.profile_row == 0 {
            self.presets = !self.presets;
            self.profile_row = 0;
        } else if self.presets {
            self.buy = self.profile_row == 1;
            self.set_preset(1);
        }
    }

    fn select_wallet(&mut self) {
        if self.profile_row == 0 {
            self.wallet_history_view = !self.wallet_history_view;
            self.profile_row = 0;
            self.until = 0;
            self.receipt = None;
            return;
        }
        if self.wallet_history_view {
            return;
        }
        if self.profile_row < 3 {
            self.until = 0;
            self.receipt = None;
        }
        if self.profile_row == 1 {
            self.deposit = !self.deposit;
        } else if self.profile_row == 2 {
            if self.exact.is_some() {
                self.edit_amount();
            } else {
                self.size = cycle(self.size, 1, Self::PERCENTS.len());
            }
        } else if self.available() {
            let Some((usd, _vnd)) = self.exchange_quote() else {
                self.say(if self.bank.is_none() {
                    "BuckMe unavailable"
                } else {
                    let full =
                        !self.deposit && self.bank >= Some(crate::platform::vise::story::MAX_BANK);
                    if self.exact.is_some() || full {
                        "Check balance or bank limit"
                    } else {
                        "Minimum transfer $1"
                    }
                });
                return;
            };
            let bank = self.bank.unwrap();
            let delta = if self.deposit { -usd } else { usd };
            let mut next = self.wallet.clone();
            let time = unix_time();
            let converted = if self.deposit {
                next.deposit_from_buckme(usd, self.vnd_per_usd, time)
            } else {
                next.withdraw_to_buckme(usd, self.vnd_per_usd, time)
            };
            if converted.is_none() {
                self.say("Insufficient balance");
                return;
            }
            self.receipt = None;
            if self.publish(next, Some((bank, delta))) {
                self.bank = Some(bank + delta);
                if self.deposit {
                    self.say(format!("Deposited ${usd} to VND"))
                } else {
                    self.receipt = Some((usd, now() + 5500));
                    self.say(format!("Withdrew ${usd} to BuckMe"))
                }
            }
        }
    }
}
