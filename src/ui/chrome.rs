use crate::app::App;
use crate::ui::{theme::*, View};
use std::ptr::null_mut;
use windows_sys::Win32::Graphics::GdiPlus::*;

impl View {
    pub(in crate::ui) fn nav(&self, tab: usize) {
        self.fill(21., 642., 318., 64., 32., 0x303034);
        self.fill(22., 643., 316., 62., 31., 0x141416);
        let graphics = self.graphics;
        for (i, label) in ["Market", "Portfolio", "Activity", "Wallet"]
            .into_iter()
            .enumerate()
        {
            let x = 63. + i as f32 * 78.;
            let on = i == tab;
            if on {
                self.fill(x - 38., 647., 76., 54., 27., 0x333438);
            }
            let fg = if on { WHITE } else { 0xb1b1b8 };
            let mut pen = null_mut();
            unsafe {
                GdipCreatePen1(color(fg), 2.1, UnitWorld, &mut pen);
                GdipSetPenLineJoin(pen, LineJoinRound);
                match i {
                    0 => {
                        // Stock chart trend icon for Market
                        GdipDrawLine(graphics, pen, x - 11., 671., x - 4., 663.);
                        GdipDrawLine(graphics, pen, x - 4., 663., x + 2., 667.);
                        GdipDrawLine(graphics, pen, x + 2., 667., x + 11., 656.);
                        GdipDrawLine(graphics, pen, x + 6., 656., x + 11., 656.);
                        GdipDrawLine(graphics, pen, x + 11., 656., x + 11., 661.);
                    }
                    1 => {
                        // Bar chart icon for Portfolio
                        for (n, h) in [9., 15., 20.].into_iter().enumerate() {
                            self.fill(x - 10. + n as f32 * 8., 674. - h, 5., h, 2., fg);
                        }
                    }
                    3 => {
                        // Wallet icon
                        GdipDrawRectangle(graphics, pen, x - 10., 656., 20., 16.);
                        self.fill(x + 2., 661., 10., 7., 3., fg);
                        self.fill(x + 4., 663., 3., 3., 1., BLACK);
                        GdipDrawLine(graphics, pen, x - 9., 659., x + 9., 659.);
                    }
                    _ => {
                        // Activity / history clock icon
                        GdipDrawEllipse(graphics, pen, x - 9., 654., 18., 18.);
                        GdipDrawLine(graphics, pen, x, 663., x, 658.);
                        GdipDrawLine(graphics, pen, x, 663., x + 5., 665.);
                    }
                }
                GdipDeletePen(pen);
            }
            self.label(
                label,
                x - 45.,
                675.,
                90.,
                13.,
                if on { WHITE } else { fg },
                true,
                1,
            );
        }
    }

    pub(in crate::ui) fn status(&self, app: &App, time: u64) {
        let info = if app.editor.is_some() {
            "Apply USD amount to review transfer"
        } else if app.search_editor.is_some() {
            "Type A-Z or ↑↓ letter, → add, ← del"
        } else if app.locked && time < app.until {
            &app.notice
        } else if app.locked {
            "Story account unavailable"
        } else if time < app.until {
            &app.notice
        } else if app.unsaved {
            "Settings in memory only"
        } else if !app.detail && app.tab == 2 {
            if app.profile_row == 0 {
                "Select  ·  Switch section"
            } else if app.presets {
                "Select  ·  Change value"
            } else {
                "↑ ↓   Scroll trade history"
            }
        } else if !app.detail && app.tab == 3 {
            if app.wallet_history_view {
                "↑ ↓  Scroll  ·  Tab / Select  Back to Transfer"
            } else {
                match app.profile_row {
                    0 => "Select / Tab  View transaction history",
                    1 => "Select  Switch direction  ·  Space / Y  Exact $",
                    2 if app.exact.is_some() => "↓  Confirm  ·  Space / Y  Use %",
                    2 => "↓  Confirm  ·  Space / Y  Exact $",
                    _ if app.exchange_quote().is_none() => "↑  Adjust amount",
                    _ if app.deposit => "Confirm to deposit from BuckMe",
                    _ => "Confirm to withdraw to BuckMe",
                }
            }
        } else if app.detail {
            if app.mode_focus {
                if app.percent() {
                    "Select to switch orders to Share count"
                } else {
                    "Select to switch orders to %"
                }
            } else {
                "↑ ↓  Size  ·  ← →  Side  ·  Space / Y  Sh / %"
            }
        } else if app.tab == 1 {
            "Select a holding to view or sell"
        } else {
            "Space / Y  Search  ·  Tab / RB  Sector"
        };
        let alert = app.locked || app.unsaved;
        self.label(
            info,
            7.,
            593.,
            346.,
            META_SIZE,
            if alert { RED } else { MUTED },
            false,
            1,
        );
        let hint = if app.editor.is_some() {
            "Shift / A  Apply  ·  R / B  Cancel"
        } else if app.search_editor.is_some() {
            "Shift / A  Done  ·  R / B  Clear"
        } else if app.detail {
            "Shift / A  Order  ·  R / B  Back (hold exit)"
        } else {
            "← → Tabs  ·  Shift / A Select  ·  R / B Close"
        };
        self.label(hint, 7., 615., 346., META_SIZE, MUTED, false, 1);
    }
}
