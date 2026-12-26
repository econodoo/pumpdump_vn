use super::{theme::*, View};
use crate::{domain::Stock, Feed};
use std::ptr::null_mut;
use windows_sys::Win32::Graphics::GdiPlus::*;

impl View {
    pub(super) fn price_chart(&self, feed: &Feed, stock: &Stock, vnd_per_usd: i64) {
        for y in (208..340).step_by(22) {
            for x in (20..345).step_by(18) {
                self.fill(x as f32, y as f32, 2., 2., 1., 0x292b2e);
            }
        }

        let points = feed.chart(&stock.ticker);
        if let Some(close) = stock.valid_price_vnd() {
            let reference = stock.reference_price_vnd.unwrap_or(close);
            let rgb = tone_i64(close - reference);
            let lo = points.iter().copied().min().unwrap_or(close);
            let hi = points.iter().copied().max().unwrap_or(close);
            let py = |val: i64| -> f32 {
                if hi == lo {
                    270.0
                } else {
                    322.0 - 94.0 * ((val - lo) as f64 / (hi - lo) as f64) as f32
                }
            };
            let y_ref = py(reference);
            let y_close = py(close);

            // Dashed reference baseline
            for x in (22..330).step_by(12) {
                self.fill(x as f32, y_ref, 6., 1.5, 0., 0x454a52);
            }
            let mut pen = null_mut();
            unsafe {
                GdipCreatePen1(color(rgb), 3.0, UnitWorld, &mut pen);
                GdipDrawLine(self.graphics, pen, 22., y_ref, 326., y_close);
                GdipDeletePen(pen);
            }
            self.fill(18., y_ref - 4., 8., 8., 4., MUTED);
            self.fill(322., y_close - 5., 10., 10., 5., WHITE);

            self.label(
                format!("Ref {}", format_usd(reference, vnd_per_usd)),
                18.,
                336.,
                160.,
                13.,
                MUTED,
                false,
                0,
            );
            self.label(
                format!("Close {} ({})", format_usd(close, vnd_per_usd), format_vnd(close)),
                148.,
                336.,
                194.,
                12.,
                WHITE,
                true,
                2,
            );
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

        // Offline closing date & currency footer
        self.label(
            format!("Market closed · {}", stock.price_date),
            16.,
            361.,
            204.,
            13.,
            GOLD,
            true,
            0,
        );
        self.label(
            format!("HOSE · {}", stock.currency),
            222.,
            361.,
            120.,
            13.,
            MUTED,
            false,
            2,
        );
    }
}
