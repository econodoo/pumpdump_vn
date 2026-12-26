use super::*;
use crate::ui::theme::{format_signed_usd, format_usd, format_vnd, short_usd, short_vnd};

#[test]
fn usd_and_vnd_formatting() {
    // 1 BuckMe USD = 1,000 VND -> 44,200 VND = $44.20
    assert_eq!(format_usd(44_200, 1_000), "$44.20");
    assert_eq!(format_usd(47_100, 1_000), "$47.10");
    assert_eq!(format_usd(43_950, 1_000), "$43.95");
    assert_eq!(format_usd(236_800, 1_000), "$236.80");
    assert_eq!(format_usd(2_000_000_000, 1_000), "$2,000,000.00");
    assert_eq!(format_signed_usd(14_500, 1_000), "+$14.50");
    assert_eq!(format_signed_usd(-20_000, 1_000), "−$20.00");
    assert_eq!(short_usd(2_000_000_000, 1_000), "$2.00M");
    assert_eq!(format_vnd(47_100), "47,100 VND");
    assert_eq!(short_vnd(25_000_000), "25.0M VND");
}

#[test]
fn render_all_screens_without_panicking() {
    let input = GdiplusStartupInput {
        GdiplusVersion: 1,
        ..Default::default()
    };
    let mut token = 0;
    assert_eq!(
        unsafe { GdiplusStartup(&mut token, &input, null_mut()) },
        Ok
    );

    let mut app = App::default();
    app.visible(true);
    app.bank = Some(1000);
    app.wallet.cash_vnd = 25_000_000;

    // Market screen
    let market_px = draw(&mut app);
    assert_eq!(market_px.len(), (WIDTH * HEIGHT * 4) as usize);

    // Stock Details screen
    app.feed.focus = "FPT".into();
    app.detail = true;
    let detail_px = draw(&mut app);
    assert_eq!(detail_px.len(), (WIDTH * HEIGHT * 4) as usize);

    // Portfolio screen
    app.detail = false;
    app.tab = 1;
    let portfolio_px = draw(&mut app);
    assert_eq!(portfolio_px.len(), (WIDTH * HEIGHT * 4) as usize);

    // Activity screen
    app.tab = 2;
    let activity_px = draw(&mut app);
    assert_eq!(activity_px.len(), (WIDTH * HEIGHT * 4) as usize);

    // Wallet screen (transfer + history)
    app.tab = 3;
    let wallet_px = draw(&mut app);
    assert_eq!(wallet_px.len(), (WIDTH * HEIGHT * 4) as usize);
    app.wallet_history_view = true;
    let wallet_hist_px = draw(&mut app);
    assert_eq!(wallet_hist_px.len(), (WIDTH * HEIGHT * 4) as usize);

    unsafe { GdiplusShutdown(token) };
}
