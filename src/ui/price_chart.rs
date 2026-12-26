use super::{theme::*, View};
use crate::{domain::Stock, Feed};
use std::ptr::null_mut;
use windows_sys::Win32::Graphics::GdiPlus::*;

const CANDLE_UP: u32 = 0x2ee58d;
const CANDLE_DOWN: u32 = 0xff5370;

impl View {
    pub(super) fn price_chart(&self, feed: &Feed, stock: &Stock, vnd_per_usd: i64) {
        // Subtle terminal grid dots
        for y in (206..335).step_by(24) {
            for x in (18..345).step_by(18) {
                self.fill(x as f32, y as f32, 2., 2., 1., 0x24272c);
            }
        }

        let candles = feed.candles(&stock.ticker);
        if !candles.is_empty() {
            let lo = candles
                .iter()
                .map(|c| c.low_vnd)
                .min()
                .unwrap_or_default();
            let hi = candles
                .iter()
                .map(|c| c.high_vnd)
                .max()
                .unwrap_or(lo);
            let span = (hi - lo).max(1) as f64;
            let top_y = 212.0f32;
            let bot_y = 326.0f32;
            let height = bot_y - top_y;
            let py = |val: i64| -> f32 {
                if hi == lo {
                    top_y + height * 0.5
                } else {
                    bot_y - height * ((val - lo) as f64 / span) as f32
                }
            };

            // Dashed close reference line at the final verified close
            if let Some(last) = candles.last() {
                let y_last = py(last.close_vnd);
                let line_col = if stock.change_pct >= 0.0 {
                    0x1e5c3e
                } else {
                    0x632433
                };
                for x in (18..340).step_by(10) {
                    self.fill(x as f32, y_last, 5., 1.2, 0., line_col);
                }
            }

            // Draw Japanese candlesticks (wicks + solid green/red bodies)
            let n = candles.len() as f32;
            let left_x = 18.0f32;
            let chart_w = 324.0f32;
            let slot = chart_w / n;
            let body_w = (slot * 0.62).clamp(3.0, 9.0);

            for (i, c) in candles.iter().enumerate() {
                let bullish = c.close_vnd >= c.open_vnd;
                let col = if bullish { CANDLE_UP } else { CANDLE_DOWN };
                let cx = left_x + (i as f32 + 0.5) * slot;
                let y_hi = py(c.high_vnd);
                let y_lo = py(c.low_vnd);
                let y_o = py(c.open_vnd);
                let y_c = py(c.close_vnd);

                // Wick
                let mut pen = null_mut();
                unsafe {
                    GdipCreatePen1(color(col), 1.6, UnitWorld, &mut pen);
                    GdipDrawLine(self.graphics, pen, cx, y_hi, cx, y_lo);
                    GdipDeletePen(pen);
                }

                // Body (minimum 2.4px height so dojis stay crisp)
                let body_top = y_o.min(y_c);
                let body_h = (y_o - y_c).abs().max(2.4);
                self.fill(cx - body_w * 0.5, body_top, body_w, body_h, 1.0, col);
            }

            // High / Low price tags inside the chart corners
            self.label(
                format!("H {}", format_usd(hi, vnd_per_usd)),
                18.,
                194.,
                140.,
                11.,
                MUTED,
                true,
                0,
            );
            self.label(
                format!("L {}", format_usd(lo, vnd_per_usd)),
                18.,
                332.,
                140.,
                11.,
                MUTED,
                true,
                0,
            );

            // Last candle OHLC summary on right
            if let Some(last) = candles.last() {
                self.label(
                    format!(
                        "O {}  H {}  L {}",
                        format_usd(last.open_vnd, vnd_per_usd),
                        format_usd(last.high_vnd, vnd_per_usd),
                        format_usd(last.low_vnd, vnd_per_usd)
                    ),
                    136.,
                    332.,
                    206.,
                    11.,
                    MUTED,
                    false,
                    2,
                );
            }
        } else if let Some(close) = stock.valid_price_vnd() {
            let reference = stock.reference_price_vnd.unwrap_or(close);
            let rgb = tone_i64(close - reference);
            let mut pen = null_mut();
            unsafe {
                GdipCreatePen1(color(rgb), 3.0, UnitWorld, &mut pen);
                GdipDrawLine(self.graphics, pen, 22., 270., 326., 270.);
                GdipDeletePen(pen);
            }
        } else {
            self.label(
                "Verified closing price unavailable",
                18.,
                258.,
                324.,
                15.,
                RED,
                true,
                1,
            );
        }

        // Offline closing date & candle timeframe footer
        self.label(
            format!("Market closed · {}", stock.price_date),
            16.,
            359.,
            200.,
            13.,
            GOLD,
            true,
            0,
        );
        self.label(
            if candles.is_empty() {
                format!("HOSE · {}", stock.currency)
            } else {
                format!("{}D Candles · HOSE", candles.len())
            },
            210.,
            359.,
            132.,
            13.,
            MUTED,
            false,
            2,
        );
    }
}
