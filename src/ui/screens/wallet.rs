use crate::app::App;
use crate::now;
use crate::ui::{theme::*, View};

impl View {
    pub(in crate::ui) fn wallet(&self, app: &App) {
        self.wallet_summary(app);
        if let Some(editor) = &app.editor {
            self.amount_editor(editor, app.deposit);
        } else {
            self.wallet_tabs(app);
            if app.wallet_history_view {
                self.wallet_history(app);
            } else {
                self.exchange_panel(app);
            }
        }
    }

    fn wallet_summary(&self, app: &App) {
        let wallet = &app.wallet;
        self.label("Wallet", 16., 66., 140., SCREEN_TITLE, WHITE, true, 0);
        self.label("BuckMe · VND", 170., 77., 172., 14., MUTED, true, 2);

        self.fill(15., 106., 330., 162., 20., 0x151723);
        // VIFC badge icon + simulation FX rate (pixel icon avoids missing Unicode star glyphs)
        self.image(crate::platform::vise::icon::pixels(), 64, 28., 120., 36., 0.);
        self.label("VIFC FX Rate", 74., 119., 175., 14., MUTED, true, 0);
        self.label(
            format!("$1 = {}", format_vnd(app.vnd_per_usd)),
            74.,
            139.,
            254.,
            19.,
            MINT,
            true,
            0,
        );

        self.fill(28., 184., 304., 1., 0., 0x303241);
        self.label("BuckMe USD", 28., 194., 144., 13., MUTED, false, 0);
        self.label("VIFC Cash", 172., 194., 160., 13., MUTED, false, 2);
        self.label(
            app.bank
                .map_or_else(|| "Unavailable".into(), |usd| format!("${}", group_i64(usd))),
            28.,
            216.,
            144.,
            18.,
            WHITE,
            true,
            0,
        );
        self.label(
            short_usd(wallet.cash_vnd, app.vnd_per_usd),
            168.,
            216.,
            164.,
            18.,
            WHITE,
            true,
            2,
        );

        if let Some((usd, _)) = app.receipt.filter(|(_, until)| now() < *until) {
            self.ring(15., 106., 330., 104., 20., 0x102a21, MINT);
            self.fill(29., 124., 38., 38., 19., MINT);
            self.label("↓", 29., 123., 38., 23., BLACK, true, 1);
            self.label("BuckMe · Credited", 77., 130., 251., 16., WHITE, true, 0);
            self.label(format!("+${}", group_i64(usd)), 28., 162., 299., 24., MINT, true, 0);
        }
    }

    fn wallet_tabs(&self, app: &App) {
        if app.profile_row == 0 {
            self.ring(12., 280., 336., 44., 14., BLACK, MINT);
        }
        for (i, title) in ["Transfer", "History"].into_iter().enumerate() {
            let active = app.wallet_history_view == (i == 1);
            let x = 18. + 162. * i as f32;
            self.label(
                title,
                x,
                289.,
                162.,
                15.,
                if active { WHITE } else { MUTED },
                true,
                1,
            );
            if active {
                self.fill(x + 48., 316., 66., 3., 1., MINT);
            }
        }
    }

    fn amount_editor(&self, e: &crate::app::AmountEdit, deposit: bool) {
        self.fill(15., 286., 330., 270., 20., PANEL);
        self.label(
            if deposit {
                "Deposit from BuckMe"
            } else {
                "Withdraw to BuckMe"
            },
            24.,
            304.,
            312.,
            18.,
            WHITE,
            true,
            1,
        );
        self.label(
            "BuckMe USD · Whole dollars",
            25.,
            336.,
            310.,
            14.,
            MUTED,
            false,
            1,
        );
        let digits = format!("{:09}", e.value);
        for (i, d) in digits.chars().enumerate() {
            let x = 33. + i as f32 * 32. + (i / 3) as f32 * 4.;
            let on = i + e.place == 8;
            self.fill(x, 378., 28., 46., 8., if on { MINT } else { BLACK });
            self.label(
                d.to_string(),
                x,
                384.,
                28.,
                22.,
                if on {
                    BLACK
                } else if i < 9 - e.value.to_string().len() {
                    0x53585c
                } else {
                    WHITE
                },
                true,
                1,
            );
        }
        self.label(
            "← → Place   ↑ ↓ Digit   0–9 Type",
            19.,
            442.,
            322.,
            14.,
            MUTED,
            false,
            1,
        );
        self.label(
            if e.value == 0 {
                "Enter at least $1".into()
            } else {
                format!("Set amount · ${}", group_i64(e.value))
            },
            21.,
            484.,
            318.,
            17.,
            if e.value == 0 { MUTED } else { MINT },
            true,
            1,
        );
    }

    fn exchange_panel(&self, app: &App) {
        self.setting(
            336.,
            "Direction",
            if app.deposit {
                "BuckMe → VND"
            } else {
                "VND → BuckMe"
            }
            .into(),
            app.profile_row == 1,
        );
        self.setting(
            402.,
            if app.exact.is_some() {
                "Exact USD"
            } else {
                "Use balance"
            },
            app.exact.map_or_else(
                || format!("{}%", app.wallet_percent()),
                |usd| format!("${}", group_i64(usd)),
            ),
            app.profile_row == 2,
        );

        let quote = app.exchange_quote();
        let (pay, receive): (String, String) = match quote {
            Some((usd, vnd)) if app.deposit => (
                format!("Pay ${} from BuckMe ({})", group_i64(usd), short_vnd(vnd)),
                format!("Deposit · +${}", group_i64(usd)),
            ),
            Some((usd, vnd)) => (
                format!("Deduct {} ({})", format_usd(vnd, app.vnd_per_usd), short_vnd(vnd)),
                format!("Withdraw · +${}", group_i64(usd)),
            ),
            None => (
                "".into(),
                if app.locked {
                    "Story account unavailable"
                } else if app.bank.is_none() {
                    "BuckMe unavailable"
                } else {
                    "Insufficient balance"
                }
                .into(),
            ),
        };
        self.label(pay, 15., 468., 330., 14., MUTED, true, 1);

        let selected = app.profile_row == 3;
        if selected {
            self.ring(12., 502., 336., 65., 21., BLACK, MINT);
        }
        self.fill(
            18.,
            508.,
            324.,
            53.,
            16.,
            if quote.is_none() {
                PANEL
            } else if selected {
                MINT
            } else {
                0x143126
            },
        );
        self.label(
            receive,
            18.,
            518.,
            324.,
            18.,
            if quote.is_none() {
                MUTED
            } else if selected {
                BLACK
            } else {
                MINT
            },
            true,
            1,
        );
    }

    fn wallet_history(&self, app: &App) {
        let history = &app.wallet.wallet_history;
        if history.is_empty() {
            self.label("No transfers yet", 18., 380., 324., 20., WHITE, true, 1);
            self.label(
                "BuckMe deposits and withdrawals appear here.",
                14.,
                418.,
                332.,
                14.,
                MUTED,
                false,
                1,
            );
            return;
        }
        let start = app.profile_row.saturating_sub(3);
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        for (i, tx) in history.iter().rev().enumerate().skip(start).take(3) {
            let y = 342. + (i - start) as f32 * 76.;
            if i + 1 == app.profile_row {
                self.ring(11., y, 338., 69., 15., 0x101c19, MINT);
            } else {
                self.fill(18., y + 70., 324., 1., 0., 0x242528);
            }
            let (tag, col, bg) = if tx.deposit {
                ("DEPOSIT", MINT, 0x113525)
            } else {
                ("WITHDRAW", GOLD, AMBER_BG)
            };
            self.fill(20., y + 10., 76., 23., 7., bg);
            self.label(tag, 20., y + 10., 76., 12., col, true, 1);
            self.label(
                format!("${}", group_i64(tx.usd)),
                104.,
                y + 7.,
                88.,
                16.,
                WHITE,
                true,
                0,
            );
            self.label(
                short_vnd(tx.vnd),
                194.,
                y + 7.,
                142.,
                15.,
                col,
                true,
                2,
            );
            let age = now.saturating_sub(tx.time);
            let ago = match age {
                0..60 => "<1m".into(),
                60..3600 => format!("{}m", age / 60),
                3600..86400 => format!("{}h", age / 3600),
                _ => format!("{}d", age / 86400),
            };
            self.label(
                format!("{ago} ago · $1 = {}", short_vnd(tx.rate)),
                20.,
                y + 40.,
                316.,
                13.,
                MUTED,
                false,
                0,
            );
        }
    }
}
