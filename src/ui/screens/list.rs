use crate::app::App;
use crate::ui::{theme::*, View};
use std::ptr::null_mut;
use windows_sys::Win32::Graphics::GdiPlus::*;

impl View {
    pub(in crate::ui) fn list(&self, app: &mut App) {
        let portfolio = app.tab != 0;
        if portfolio {
            self.portfolio_list(app);
        } else {
            self.market_list(app);
        }
    }

    fn market_list(&self, app: &mut App) {
        // Header + Market closed badge
        self.label("VIFC Market", 16., 65., 155., 20., WHITE, true, 0);
        self.fill(168., 67., 178., 25., 10., AMBER_BG);
        self.label(
            format!("Closed · {}", app.feed.price_date),
            168.,
            69.,
            178.,
            13.,
            GOLD,
            true,
            1,
        );

        // Search or Sector filter strip
        if let Some(search) = &app.search_editor {
            let active_ch = (b'A' + search.letter as u8) as char;
            self.ring(14., 101., 332., 36., 11., 0x101c19, MINT);
            let shown = if search.query.is_empty() {
                format!("Search: [{active_ch}]")
            } else {
                format!("Search: {} [{active_ch}]", search.query)
            };
            self.label(shown, 24., 107., 312., 15., WHITE, true, 0);
        } else {
            self.fill(14., 101., 184., 32., 10., PANEL);
            let filter_text = format!("Sector: {}", app.sector_label());
            self.label(filter_text, 22., 105., 168., 13., WHITE, true, 0);

            self.fill(204., 101., 142., 32., 10., PANEL);
            let search_label = if app.search_query.is_empty() {
                format!("{} stocks", app.items().len())
            } else {
                format!("Q: {}", app.search_query)
            };
            self.label(
                search_label,
                210.,
                105.,
                130.,
                13.,
                if app.search_query.is_empty() {
                    MUTED
                } else {
                    MINT
                },
                true,
                1,
            );
        }

        let rows = app.items();
        app.index = app.index.min(rows.len().saturating_sub(1));
        if rows.is_empty() {
            self.label("No matching stocks", 20., 300., 320., 19., WHITE, true, 1);
            self.label(
                "Press R / B to reset filter or search",
                10.,
                336.,
                340.,
                14.,
                MUTED,
                false,
                1,
            );
            return;
        }

        let start = app.index.saturating_sub(4);
        for (i, stock) in rows.iter().enumerate().skip(start).take(5) {
            let y = 148. + (i - start) as f32 * 87.;
            if app.index == i {
                self.ring(8., y, 344., 80., 16., 0x101914, 0x73c994);
            } else {
                self.fill(18., y + 83., 324., 1., 0., 0x202023);
            }
            self.stock_avatar(stock, 20., y + 15.);
            self.label(&stock.ticker, 76., y + 8., 72., 18., WHITE, true, 0);

            // Mini 24-day trend sparkline in green/red between ticker and price
            let series = app.feed.chart(&stock.ticker);
            if series.len() > 1 {
                let lo = series.iter().copied().min().unwrap_or(0);
                let hi = series.iter().copied().max().unwrap_or(lo);
                let trend_col = tone_f64(stock.change_pct);
                let pt = |n: usize| -> (f32, f32) {
                    let px = 148.0 + 56.0 * n as f32 / (series.len() - 1) as f32;
                    let py = if hi == lo {
                        y + 22.0
                    } else {
                        y + 33.0 - 21.0 * ((series[n] - lo) as f64 / (hi - lo) as f64) as f32
                    };
                    (px, py)
                };
                let mut pen = null_mut();
                unsafe {
                    GdipCreatePen1(color(trend_col), 1.8, UnitWorld, &mut pen);
                    for k in 1..series.len() {
                        let (x1, y1) = pt(k - 1);
                        let (x2, y2) = pt(k);
                        GdipDrawLine(self.graphics, pen, x1, y1, x2, y2);
                    }
                    GdipDeletePen(pen);
                }
            }

            let subtitle = match stock.valid_price_vnd() {
                Some(p) => format!("{} · {}", stock.name, format_vnd(p)),
                None => format!("{} · {}", stock.name, stock.sector),
            };
            self.label(subtitle, 76., y + 40., 174., 12., MUTED, false, 0);

            if let Some(price) = stock.valid_price_vnd() {
                let price_str = format_usd(price, app.vnd_per_usd);
                let (bg, fg, sign) = if stock.change_pct >= 0.0 {
                    (0x10361e, MINT, "+")
                } else {
                    (0x401820, RED, "")
                };
                self.label(
                    &price_str,
                    214.,
                    y + 7.,
                    126.,
                    if price_str.len() > 9 { 16. } else { 19. },
                    fg,
                    true,
                    2,
                );
                self.fill(260., y + 41., 78., 25., 7., bg);
                self.label(
                    format!("{sign}{:.2}%", stock.change_pct),
                    260.,
                    y + 42.,
                    78.,
                    13.,
                    fg,
                    true,
                    1,
                );
            } else {
                self.label("Unavailable", 216., y + 14., 124., 15., RED, true, 2);
                self.label("No verified price", 206., y + 43., 134., 12., MUTED, false, 2);
            }
        }
    }

    fn portfolio_list(&self, app: &mut App) {
        self.label("Portfolio", 16., 64., 150., SCREEN_TITLE, WHITE, true, 0);
        self.label(
            format!("{} open", app.wallet.positions.len()),
            174.,
            74.,
            168.,
            14.,
            MUTED,
            true,
            2,
        );

        // Portfolio summary card: Total Value, P&L, Invested Cost, Available Cash
        let total_val = app.total_portfolio_value_vnd();
        let cash = app.wallet.cash_vnd;
        let invested = app.wallet.holdings_cost_vnd();
        let unreal = app.unrealized_pnl_vnd();
        let total_pnl = unreal.saturating_add(app.wallet.realized_pnl_vnd);

        self.fill(14., 106., 332., 106., 16., PANEL);
        self.label("Total portfolio value", 26., 114., 190., 13., MUTED, false, 0);
        let pnl_pct_label = if invested > 0 {
            format!("P&L ({:+.1}%)", 100.0 * unreal as f64 / invested as f64)
        } else {
            "P&L".to_owned()
        };
        self.label(pnl_pct_label, 198., 114., 136., 13., tone_i64(total_pnl), true, 2);
        let total_str = format_usd(total_val, app.vnd_per_usd);
        self.label(
            &total_str,
            26.,
            133.,
            184.,
            if total_str.len() > 11 { 16. } else { 19. },
            WHITE,
            true,
            0,
        );
        let pnl_str = format_signed_usd(total_pnl, app.vnd_per_usd);
        self.label(
            &pnl_str,
            196.,
            135.,
            138.,
            if pnl_str.len() > 11 { 13. } else { 15. },
            tone_i64(total_pnl),
            true,
            2,
        );
        self.fill(26., 168., 308., 1., 0., 0x2c2f36);
        self.label(
            format!("Cost {}", short_usd(invested, app.vnd_per_usd)),
            26.,
            177.,
            154.,
            13.,
            MUTED,
            true,
            0,
        );
        self.label(
            format!("Cash {}", short_usd(cash, app.vnd_per_usd)),
            180.,
            177.,
            154.,
            13.,
            MINT,
            true,
            2,
        );

        let rows = app.items();
        app.index = app.index.min(rows.len().saturating_sub(1));
        if rows.is_empty() {
            self.label("No shares owned", 20., 314., 320., 19., WHITE, true, 1);
            self.label(
                "Deposit from BuckMe in Wallet, then buy in Market",
                10.,
                350.,
                340.,
                14.,
                MUTED,
                false,
                1,
            );
            return;
        }

        let start = app.index.saturating_sub(3);
        for (i, stock) in rows.iter().enumerate().skip(start).take(4) {
            let y = 228. + (i - start) as f32 * 88.;
            if app.index == i {
                self.ring(8., y, 344., 80., 16., 0x101914, 0x73c994);
            } else {
                self.fill(18., y + 83., 324., 1., 0., 0x202023);
            }
            self.stock_avatar(stock, 20., y + 15.);
            let pos = &app.wallet.positions[&stock.ticker];
            self.label(&stock.ticker, 76., y + 8., 112., 18., WHITE, true, 0);
            self.label(
                format!("{} shares", group_u64(pos.shares)),
                76.,
                y + 39.,
                136.,
                14.,
                MUTED,
                false,
                0,
            );

            if let Some(price) = stock.valid_price_vnd() {
                let value = pos.market_value_vnd(price).unwrap_or(0);
                let pnl = pos.unrealized_pnl_vnd(price).unwrap_or(0);
                let pct = if pos.cost_vnd > 0 {
                    100.0 * pnl as f64 / pos.cost_vnd as f64
                } else {
                    0.0
                };
                self.label(
                    short_usd(value, app.vnd_per_usd),
                    206.,
                    y + 8.,
                    132.,
                    17.,
                    WHITE,
                    true,
                    2,
                );
                let (bg, fg, sign) = if pnl >= 0 {
                    (0x10361e, MINT, "+")
                } else {
                    (0x401820, RED, "")
                };
                self.fill(252., y + 41., 86., 25., 7., bg);
                self.label(
                    format!("{sign}{pct:.1}%"),
                    252.,
                    y + 42.,
                    86.,
                    13.,
                    fg,
                    true,
                    1,
                );
            } else {
                self.label("Unavailable", 216., y + 14., 124., 15., RED, true, 2);
            }
        }
    }
}
