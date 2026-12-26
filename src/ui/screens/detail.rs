use crate::app::App;
use crate::domain::Stock;
use crate::ui::{theme::*, View};

impl View {
    pub(in crate::ui) fn detail(&self, app: &App) {
        let Some(stock) = app.feed.latest.get(&app.feed.focus) else {
            return;
        };
        self.instrument(stock, app.vnd_per_usd);
        self.price_chart(&app.feed, stock, app.vnd_per_usd);
        self.position(app, stock);
        self.trade_buttons(app, stock);
    }

    fn instrument(&self, stock: &Stock, vnd_per_usd: i64) {
        self.stock_avatar(stock, 18., 72.);
        self.label(&stock.ticker, 76., 67., 136., 20., WHITE, true, 0);
        self.label(&stock.company_name, 76., 96., 182., 12., MUTED, false, 0);
        self.label(&stock.sector, 76., 114., 160., 12., GOLD, true, 0);

        // Prominent colored daily change pill (top-right)
        let (badge_bg, badge_fg, sign) = if stock.change_pct >= 0.0 {
            (0x10361e, MINT, "+")
        } else {
            (0x401820, RED, "")
        };
        self.fill(254., 72., 90., 28., 9., badge_bg);
        self.label(
            format!("{sign}{:.2}%", stock.change_pct),
            254.,
            74.,
            90.,
            15.,
            badge_fg,
            true,
            1,
        );
        self.label("DAILY CHG", 254., 104., 90., 10., MUTED, true, 1);

        if let Some(price) = stock.valid_price_vnd() {
            let price_str = format_usd(price, vnd_per_usd);
            let price_col = tone_f64(stock.change_pct);
            self.label(&price_str, 16., 138., 154., 25., price_col, true, 0);

            // Dollar change beside price (e.g. "+$1.60" or "-$0.45") + exact VND
            let delta_vnd = stock
                .reference_price_vnd
                .map(|r| price - r)
                .unwrap_or(0);
            self.label(
                format!(
                    "{}  ·  {}",
                    format_signed_usd(delta_vnd, vnd_per_usd),
                    format_vnd(price)
                ),
                16.,
                171.,
                214.,
                12.,
                badge_fg,
                true,
                0,
            );
        } else {
            self.label("Unavailable", 16., 142., 220., 22., RED, true, 0);
        }

        // Prominent Market closed pill
        self.fill(228., 145., 116., 25., 9., AMBER_BG);
        self.label("Market closed", 228., 147., 116., 12., GOLD, true, 1);
    }

    fn position(&self, app: &App, stock: &Stock) {
        let rate = app.vnd_per_usd;
        if let Some(pos) = app.wallet.positions.get(&stock.ticker) {
            self.fill(14., 392., 332., 92., 16., PANEL);
            self.label("Shares owned", 24., 398., 160., 14., MINT, true, 0);
            self.label("Unrealized P&L", 184., 398., 150., 14., MUTED, true, 2);

            let val_str = stock
                .valid_price_vnd()
                .and_then(|p| pos.market_value_vnd(p))
                .map(|v| format_usd(v, rate))
                .unwrap_or_else(|| "—".into());
            self.label(
                &val_str,
                24.,
                420.,
                166.,
                if val_str.len() > 11 { 15. } else { 18. },
                WHITE,
                true,
                0,
            );
            self.label(
                format!(
                    "{} {} · avg {}",
                    group_u64(pos.shares),
                    stock.ticker,
                    format_usd(pos.avg_cost_vnd(), rate)
                ),
                24.,
                453.,
                195.,
                13.,
                MUTED,
                false,
                0,
            );

            if let Some(pnl) = stock
                .valid_price_vnd()
                .and_then(|p| pos.unrealized_pnl_vnd(p))
            {
                let pct = if pos.cost_vnd > 0 {
                    100.0 * pnl as f64 / pos.cost_vnd as f64
                } else {
                    0.0
                };
                let c = tone_i64(pnl);
                self.label(format_signed_usd(pnl, rate), 184., 420., 150., 15., c, true, 2);
                self.label(format!("{pct:+.2}%"), 204., 453., 130., 13., c, true, 2);
            } else {
                self.label("Unavailable", 190., 424., 144., 14., RED, true, 2);
            }
        } else {
            self.fill(14., 412., 332., 54., 14., PANEL);
            self.label("Available cash", 24., 426., 130., 14., MUTED, true, 0);
            self.label(
                format_usd(app.wallet.cash_vnd, rate),
                150.,
                425.,
                184.,
                16.,
                WHITE,
                true,
                2,
            );
        }
    }

    fn trade_buttons(&self, app: &App, stock: &Stock) {
        if !stock.is_tradable() {
            self.fill(14., 497., 332., 71., 15., PANEL);
            self.label("Unavailable for trading", 14., 505., 332., 18., WHITE, true, 1);
            self.label(
                "Missing verified closing price",
                14.,
                536.,
                332.,
                14.,
                RED,
                true,
                1,
            );
            return;
        }
        let toggle = app.mode_focus;
        if toggle {
            self.ring(9., 491., 83., 83., 20., BLACK, MINT);
        }
        self.fill(15., 497., 71., 71., 15., if toggle { MINT } else { PANEL });
        let ink = if toggle { BLACK } else { MINT };
        self.label(
            if app.percent() { "%" } else { "Sh" },
            15.,
            500.,
            71.,
            20.,
            ink,
            true,
            1,
        );
        self.label("⇄", 15., 527., 71., 22., ink, true, 1);

        for (i, (side, accent)) in [("Buy", MINT), ("Sell", RED)].into_iter().enumerate() {
            let x = 98. + i as f32 * 129.;
            let selected = !toggle && app.buy == (i == 0);
            if selected {
                self.ring(x - 6., 491., 129., 83., 20., BLACK, accent);
            }
            self.fill(
                x,
                497.,
                117.,
                71.,
                15.,
                if selected { accent } else { PANEL },
            );
            self.label(
                side,
                x,
                500.,
                117.,
                21.,
                if selected { BLACK } else { WHITE },
                true,
                1,
            );
            let amount = app.size_label(i == 0);
            self.label(
                amount,
                x,
                534.,
                117.,
                15.,
                if selected { BLACK } else { MUTED },
                true,
                1,
            );
        }
    }
}
