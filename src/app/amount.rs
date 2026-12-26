use super::{cycle, AmountEdit, App, SearchEdit};
use crate::keys::{VK_0, VK_9, VK_A, VK_BACK, VK_DOWN, VK_LEFT, VK_R, VK_RETURN, VK_RIGHT, VK_UP, VK_Z};
use crate::platform::vise::story::MAX_BANK;

impl App {
    /// Compute an exact, zero-rounding-exploit BuckMe <-> VND transfer quote `(usd, vnd)`.
    pub fn exchange_quote(&self) -> Option<(i64, i64)> {
        if !self.available() || self.vnd_per_usd <= 0 {
            return None;
        }
        let bank = self.bank?;
        let pct = self.wallet_percent();
        let usd = if self.deposit {
            match self.exact {
                Some(n) => n,
                None => ((bank.max(0) as i128 * pct as i128) / 100)
                    .min(MAX_BANK as i128) as i64,
            }
        } else {
            let max_usd = self.wallet.max_withdrawable_usd(self.vnd_per_usd);
            match self.exact {
                Some(n) => n,
                None => ((max_usd as i128 * pct as i128) / 100)
                    .min(MAX_BANK as i128) as i64,
            }
        };

        if !(1..=MAX_BANK).contains(&usd) {
            return None;
        }
        if self.deposit {
            if usd > bank {
                return None;
            }
            let vnd = usd.checked_mul(self.vnd_per_usd)?;
            self.wallet.cash_vnd.checked_add(vnd)?;
            Some((usd, vnd))
        } else {
            if usd > MAX_BANK - bank {
                return None;
            }
            let vnd = usd.checked_mul(self.vnd_per_usd)?;
            if vnd <= 0 || self.wallet.cash_vnd < vnd {
                return None;
            }
            Some((usd, vnd))
        }
    }

    pub(super) fn edit_amount(&mut self) {
        self.editor = Some(AmountEdit {
            value: self.exact.unwrap_or(0),
            place: 0,
            typing: false,
        });
        self.until = 0;
        self.receipt = None;
        self.profile_row = 2;
    }

    pub(super) fn edit_key(&mut self, key: u16) {
        let Some(e) = self.editor.as_mut() else {
            return;
        };
        match key {
            VK_R => self.editor = None,
            VK_RETURN => {
                if e.value == 0 {
                    return;
                }
                self.exact = Some(e.value);
                self.editor = None;
                self.profile_row = 3;
            }
            VK_LEFT | VK_RIGHT => {
                e.place = cycle(e.place, if key == VK_LEFT { 1 } else { -1 }, 9);
                e.typing = false;
            }
            VK_UP | VK_DOWN => {
                let unit = 10_i64.pow(e.place as u32);
                let old = (e.value / unit) % 10;
                let digit = (old + if key == VK_UP { 1 } else { 9 }) % 10;
                e.value += (digit - old) * unit;
                e.typing = false;
            }
            VK_0..=VK_9 => {
                if !e.typing {
                    e.value = 0;
                }
                if e.value < 100_000_000 {
                    e.value = e.value * 10 + i64::from(key - VK_0);
                }
                e.place = 0;
                e.typing = true;
            }
            VK_BACK => {
                e.value /= 10;
                e.place = 0;
                e.typing = true;
            }
            _ => {}
        }
    }

    pub(super) fn open_search(&mut self) {
        self.search_editor = Some(SearchEdit {
            query: self.search_query.clone(),
            letter: 0,
        });
        self.index = 0;
        self.until = 0;
    }

    pub(super) fn search_key(&mut self, key: u16) {
        let Some(s) = self.search_editor.as_mut() else {
            return;
        };
        match key {
            VK_R => {
                self.search_query.clear();
                self.search_editor = None;
                self.index = 0;
            }
            VK_RETURN => {
                self.search_query = s.query.clone();
                self.search_editor = None;
                self.index = 0;
            }
            VK_UP | VK_DOWN => {
                s.letter = cycle(s.letter, if key == VK_UP { 1 } else { -1 }, 26);
            }
            VK_RIGHT => {
                if s.query.len() < 8 {
                    let ch = (b'A' + s.letter as u8) as char;
                    s.query.push(ch);
                    self.index = 0;
                }
            }
            VK_LEFT | VK_BACK => {
                s.query.pop();
                self.index = 0;
            }
            VK_A..=VK_Z => {
                if s.query.len() < 8 {
                    let ch = (key as u8) as char;
                    s.query.push(ch);
                    self.index = 0;
                }
            }
            _ => {}
        }
    }
}
