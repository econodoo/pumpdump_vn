mod avatars;
mod canvas;
mod chrome;
mod price_chart;
mod screens;
#[cfg(test)]
mod tests;
mod theme;

use crate::{app::App, now};
use canvas::View;
use std::ptr::null_mut;
use theme::*;
use windows_sys::Win32::Graphics::GdiPlus::*;

pub const WIDTH: i32 = 360;
pub const HEIGHT: i32 = 720;
pub const PARGB32: i32 = 0x000e200b;

impl View {
    fn draw(&self, app: &mut App) {
        let time = now();
        // Top app bar with distinct VIFC icon and cash pill (ASCII-only title for crisp GDI+ rendering)
        self.image(crate::platform::vise::icon::pixels(), 64, 14., 13., 32., 0.);
        self.label("VIFC", 52., 15., 152., 19., WHITE, true, 0);
        if app.detail || app.tab == 0 {
            self.fill(208., 14., 138., 32., 16., 0x16271f);
            let cash = short_usd(app.wallet.cash_vnd, app.vnd_per_usd);
            self.label(
                &cash,
                208.,
                17.,
                138.,
                if cash.len() > 11 { 13. } else { 15. },
                MINT,
                true,
                1,
            );
        } else {
            self.fill(244., 17., 102., 26., 12., AMBER_BG);
            self.label("VIFC · HOSE", 244., 19., 102., 12., GOLD, true, 1);
        }
        self.fill(0., 59., 360., 1., 0., 0x202124);

        if app.detail {
            self.detail(app);
        } else if app.tab == 2 {
            self.profile(app);
        } else if app.tab == 3 {
            self.wallet(app);
        } else {
            self.list(app);
        }
        self.status(app, time);
        self.nav(app.tab);
    }
}

pub fn draw(app: &mut App) -> Vec<u8> {
    let mut pixels = vec![0; (WIDTH * HEIGHT * 4) as usize];
    let mut bitmap = null_mut();
    unsafe {
        if GdipCreateBitmapFromScan0(
            WIDTH,
            HEIGHT,
            WIDTH * 4,
            PARGB32,
            pixels.as_mut_ptr(),
            &mut bitmap,
        ) == Ok
        {
            {
                let view = View::new(bitmap);
                view.draw(app);
            }
            GdipDisposeImage(bitmap.cast());
        }
    }
    pixels
}
