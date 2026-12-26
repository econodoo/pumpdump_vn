use super::*;

#[test]
fn market_loads_all_25_stocks_offline_with_filter_and_search() {
    let dir = Fixture::new();
    let mut app = App::default();
    let _bridge = bind_new(&mut app, &dir);
    app.visible(true);

    // All 25 VN30 stocks display offline immediately
    assert!(app.feed.market_closed);
    assert_eq!(app.feed.price_date, "2026-12-25");
    assert_eq!(app.items().len(), 25);

    // Sector filter via Tab cycles to Banks (12 VN30 banks in our 25-stock list)
    app.key(VK_TAB);
    assert_eq!(app.sector_label(), "Banks");
    let banks = app.items();
    assert!(!banks.is_empty());
    assert!(banks.iter().all(|s| s.sector == "Banks"));

    // Reset filter with Back (R)
    app.key(VK_R);
    assert_eq!(app.sector_label(), "All");
    assert_eq!(app.items().len(), 25);

    // Search via Space + typing "FPT"
    app.key(VK_SPACE);
    assert!(app.search_editor.is_some());
    for ch in [b'F', b'P', b'T'] {
        app.key(u16::from(ch));
    }
    app.key(VK_RETURN);
    assert!(app.search_editor.is_none());
    assert_eq!(app.search_query, "FPT");
    let matched = app.items();
    assert_eq!(matched.len(), 1);
    assert_eq!(matched[0].ticker, "FPT");
    assert_eq!(matched[0].price_vnd, Some(47_100));

    // Back clears search without closing the app
    app.key(VK_R);
    assert!(app.feed.active);
    assert_eq!(app.items().len(), 25);
}

#[test]
fn buckme_deposit_buy_sell_withdraw_and_wallet_history() {
    let dir = Fixture::new();
    let mut app = App::default();
    let bridge = bind_new(&mut app, &dir);
    app.visible(true);
    app.bank = Some(4_000);

    // Navigate Left from Market (0) -> Wallet (3)
    app.key(VK_LEFT);
    assert_eq!(app.tab, 3);
    // Default deposit = true, wallet_percent = 25% of $4,000 = $1,000 -> 1,000,000 VND (at $1 = 1,000 VND)
    assert_eq!(app.exchange_quote(), Some((1_000, 1_000_000)));

    // Move to Confirm button (row 3) and execute Deposit
    app.profile_row = 3;
    let after_deposit = tick(&bridge, || app.key(VK_RETURN));
    assert_eq!(app.bank, Some(3_000));
    assert_eq!(app.wallet.cash_vnd, 1_000_000);
    assert_eq!(app.wallet.wallet_history.len(), 1);
    assert!(app.wallet.wallet_history[0].deposit);
    assert_eq!(app.wallet.wallet_history[0].usd, 1_000);
    assert_eq!(app.wallet.wallet_history[0].vnd, 1_000_000);

    // Switch back to Market (0), search FPT, open Stock Details, buy 10 shares (471,000 VND = $471.00)
    app.key(VK_RIGHT);
    assert_eq!(app.tab, 0);
    app.search_query = "FPT".into();
    app.key(VK_RETURN);
    assert!(app.detail);
    assert_eq!(app.feed.focus, "FPT");
    assert!(app.buy);
    assert_eq!(app.buy_share_preset(), 10);

    tick(&bridge, || app.key(VK_RETURN));
    assert_eq!(app.wallet.cash_vnd, 1_000_000 - 471_000);
    assert_eq!(app.wallet.positions["FPT"].shares, 10);
    assert_eq!(app.total_portfolio_value_vnd(), 1_000_000);
    assert_eq!(app.holdings_value_vnd(), 471_000);
    assert_eq!(app.unrealized_pnl_vnd(), 0);

    // Go back, switch to Portfolio (1), open FPT (defaults to Sell 100%)
    app.key(VK_R);
    app.search_query.clear();
    app.key(VK_RIGHT);
    assert_eq!(app.tab, 1);
    assert_eq!(app.items().len(), 1);
    app.key(VK_RETURN);
    assert!(app.detail && !app.buy);
    assert!(app.percent());
    tick(&bridge, || app.key(VK_RETURN));
    assert!(app.wallet.positions.is_empty());
    assert_eq!(app.wallet.cash_vnd, 1_000_000);

    // Withdraw $400 back to BuckMe using exact USD editor
    app.key(VK_R);
    app.key(VK_RIGHT); // Activity (2)
    app.key(VK_RIGHT); // Wallet (3)
    assert_eq!(app.tab, 3);
    app.profile_row = 1;
    app.key(VK_RETURN); // switch direction to VND -> BuckMe
    assert!(!app.deposit);
    app.key(VK_SPACE); // open exact USD editor
    for digit in b"400" {
        app.key(u16::from(*digit));
    }
    app.key(VK_RETURN); // applies exact=$400 and moves to row 3 (Confirm)
    assert_eq!(app.exact, Some(400));
    assert_eq!(app.exchange_quote(), Some((400, 400_000)));
    let after_withdraw = tick(&bridge, || app.key(VK_RETURN));
    assert_eq!(app.bank, Some(3_400));
    assert_eq!(app.wallet.cash_vnd, 600_000);
    assert_eq!(app.wallet.wallet_history.len(), 2);
    assert!(!app.wallet.wallet_history[1].deposit);

    // Verify story save isolation when switching between snapshots
    let mut restored = App::default();
    restored.bind(dir.0.clone(), bridge);
    restored.apply_story(Some((2, after_deposit)));
    assert_eq!(restored.wallet.cash_vnd, 1_000_000);
    assert_eq!(restored.wallet.wallet_history.len(), 1);

    restored.apply_story(Some((3, after_withdraw)));
    assert_eq!(restored.wallet.cash_vnd, 600_000);
    assert_eq!(restored.wallet.wallet_history.len(), 2);
    assert_eq!(restored.wallet.history.len(), 2);
}

#[test]
fn insufficient_funds_and_rounding_protection_in_app() {
    let dir = Fixture::new();
    let mut app = App::default();
    let _bridge = bind_new(&mut app, &dir);
    app.visible(true);

    // Cash = 950 VND (< $1 BuckMe at 1,000 VND/USD) -> withdraw MUST be rejected
    app.wallet.cash_vnd = 950;
    app.tab = 3;
    app.deposit = false;
    app.size = 3; // 100%
    assert_eq!(app.exchange_quote(), None);

    // Cash = 44,200 VND ($44.20) -> 100% withdraw only allows $44 (44,000 VND), never $45
    app.wallet.cash_vnd = 44_200;
    assert_eq!(app.exchange_quote(), Some((44, 44_000)));

    // Try buying 10 shares of VIC (2,368,000 VND = $2,368.00) with only 44,200 VND -> blocked
    app.tab = 0;
    app.detail = true;
    app.buy = true;
    app.feed.focus = "VIC".into();
    assert!(!app.execute_order());
    assert_eq!(app.wallet.cash_vnd, 44_200);
    assert!(app.wallet.positions.is_empty());
}

#[test]
fn unavailable_stock_without_verified_price_cannot_be_traded() {
    let provider = OfflineVn30Provider::from_stocks(
        vec![VnStock {
            ticker: "TBD".into(),
            name: "Unverified Co".into(),
            company_name: "Unverified Company JSC".into(),
            closing_price_vnd: None,
            reference_price_vnd: None,
            change_pct: 0.0,
            price_date: PRICE_DATE.into(),
            currency: CURRENCY.into(),
            sector: "Banks".into(),
        }],
        PRICE_DATE,
    );
    let dir = Fixture::new();
    let mut app = App::with_market(Market::with_provider(Box::new(provider)));
    let _bridge = bind_new(&mut app, &dir);
    app.visible(true);
    app.wallet.cash_vnd = 10_000_000;
    app.feed.focus = "TBD".into();
    app.detail = true;
    app.buy = true;

    assert!(!app.execute_order());
    assert_eq!(app.notice, "Unavailable for trading");
    assert_eq!(app.wallet.cash_vnd, 10_000_000);
    assert!(app.wallet.positions.is_empty());
}

#[test]
fn back_key_exits_detail_and_closes_app() {
    let dir = Fixture::new();
    let mut app = App::default();
    let _bridge = bind_new(&mut app, &dir);
    app.visible(true);
    assert!(app.feed.active);

    // Open first stock detail with A / Enter, then press B / R to go back to Market
    app.key(VK_RETURN);
    assert!(app.detail);
    app.key(VK_R);
    assert!(!app.detail);
    assert!(app.feed.active);

    // Press B / R again on Market (no filter/search) to exit the phone app
    app.key(VK_R);
    assert!(!app.feed.active);
}
