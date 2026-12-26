use super::{App, Ledger, PathBuf};
use crate::storage::settings::{read_exchange_rate, read_preset, save_settings, settings};

impl App {
    pub fn bind(&mut self, dir: PathBuf, bridge: crate::platform::vise::story::Bridge) {
        self.locked = true;
        self.bridge = Some(bridge);
        self.file = dir.join("settings.json");
        if let Some(data) = settings(&self.file) {
            self.bid = read_preset(&data, "quickBuyShares", Self::SHARE_PRESETS.len(), self.bid);
            self.sell_shares = read_preset(
                &data,
                "quickSellShares",
                Self::SHARE_PRESETS.len(),
                self.sell_shares,
            );
            self.buy_percent =
                read_preset(&data, "buyPercent", Self::PERCENTS.len(), self.buy_percent);
            self.ask = read_preset(&data, "quickSellPercent", Self::PERCENTS.len(), self.ask);
            self.percent_mode = data.get("percentMode").and_then(|v| v.as_bool());
            self.vnd_per_usd = read_exchange_rate(&data);
        }
    }

    pub fn apply_story(&mut self, story: Option<(u64, Vec<u8>)>) {
        self.feed.focus.clear();
        self.feed.reload();
        self.detail = false;
        self.editor = None;
        self.search_editor = None;
        self.exact = None;
        self.index = 0;
        self.profile_row = 0;
        self.receipt = None;
        self.bank = None;
        self.until = 0;
        let account = story.and_then(|(g, bytes)| {
            self.generation = g;
            self.bridge.as_ref()?;
            if bytes.is_empty() {
                Some(Ledger::demo_crash_portfolio())
            } else {
                crate::storage::snapshot::decode(self.file.parent()?, &bytes)
            }
        });
        self.locked = account.is_none();
        self.wallet = account.unwrap_or_default();
        diag!(
            "story.load generation={} locked={}",
            self.generation,
            self.locked
        );
    }

    pub(super) fn publish(&mut self, candidate: Ledger, transfer: Option<(i64, i64)>) -> bool {
        use crate::platform::vise::story::Outcome;
        let Some(bridge) = self.bridge.as_ref().filter(|_| !self.locked) else {
            return false;
        };
        let Some(dir) = self.file.parent() else {
            return false;
        };
        match bridge.submit(dir, self.generation, &candidate, &self.wallet, transfer) {
            Outcome::Ok => {
                self.wallet = candidate;
                true
            }
            Outcome::Rejected => {
                self.say("Save or transfer declined");
                false
            }
            Outcome::Uncertain => {
                self.locked = true;
                self.say("Reload your story save");
                false
            }
        }
    }

    pub(super) fn persist_presets(&mut self) -> bool {
        let result = if self.file.as_os_str().is_empty() {
            Err(("unavailable", 0))
        } else {
            save_settings(
                &self.file,
                self.bid,
                self.ask,
                self.sell_shares,
                self.buy_percent,
                self.percent_mode,
                self.vnd_per_usd,
            )
        };
        self.unsaved = result.is_err();
        if let Err((stage, error)) = result {
            diag!("save.failed kind=preset stage={stage} error={error}");
            self.say("Settings kept in memory");
        }
        !self.unsaved
    }
}
