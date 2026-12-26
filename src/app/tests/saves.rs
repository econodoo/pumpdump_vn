use super::*;
use serde_json::Value;

#[test]
fn settings_and_configurable_exchange_rate_survive_reload() {
    let dir = Fixture::new();
    fs::write(
        dir.file("settings.json"),
        r#"{"quickBuyShares":4,"quickSellPercent":2,"quickSellShares":3,"buyPercent":1,"percentMode":false,"vndPerUsd":26000}"#,
    )
    .unwrap();

    let mut app = App::default();
    let bridge = bind_new(&mut app, &dir);
    assert_eq!(app.buy_share_preset(), 50);
    assert_eq!(app.sell_share_preset(), 25);
    assert_eq!(app.vnd_per_usd, 26_000);
    assert!(!app.percent());

    // Deposit $10 at custom rate 26,000 VND/USD -> 260,000 VND
    app.bank = Some(100);
    app.deposit = true;
    app.exact = Some(10);
    assert_eq!(app.exchange_quote(), Some((10, 260_000)));

    // Persist updated presets
    app.bid = 5; // 100 shares
    assert!(app.persist_presets());
    let data: Value =
        serde_json::from_slice(&fs::read(dir.file("settings.json")).unwrap()).unwrap();
    assert_eq!(data["quickBuyShares"], 5);
    assert_eq!(data["vndPerUsd"], 26_000);

    // Invalid story save locks the account cleanly
    let mut restored = App::default();
    restored.bind(dir.0.clone(), bridge);
    assert_eq!(restored.buy_share_preset(), 100);
    assert_eq!(restored.vnd_per_usd, 26_000);
    restored.apply_story(Some((2, b"corrupt blob".to_vec())));
    assert!(restored.locked);
    restored.apply_story(Some((3, Vec::new())));
    assert!(!restored.locked);
    assert_eq!(restored.wallet.cash_vnd, 0);
}

#[test]
fn story_saves_isolate_separate_playthroughs() {
    let dir = Fixture::new();
    let mut app = App::default();
    let _bridge = bind_new(&mut app, &dir);

    let mut story_a = Ledger::default();
    story_a.deposit_from_buckme(2_000, DEFAULT_VND_PER_USD, 100);
    let fpt = app.feed.quote("FPT").unwrap();
    assert!(story_a.buy_shares(&fpt, 10, 101));

    let mut story_b = Ledger::default();
    story_b.deposit_from_buckme(500, DEFAULT_VND_PER_USD, 200);
    let vcb = app.feed.quote("VCB").unwrap();
    assert!(story_b.buy_shares(&vcb, 5, 201));

    let blob_a = crate::storage::snapshot::encode(&dir.0, &story_a).unwrap();
    let blob_b = crate::storage::snapshot::encode(&dir.0, &story_b).unwrap();
    assert!(blob_a.starts_with(b"VNS2"));
    assert!(blob_b.starts_with(b"VNS2"));

    // Load story A
    app.apply_story(Some((10, blob_a.clone())));
    assert!(!app.locked);
    assert_eq!(app.wallet, story_a);

    // Switch to story B -> completely isolated balances and positions
    app.apply_story(Some((11, blob_b)));
    assert!(!app.locked);
    assert_eq!(app.wallet, story_b);
    assert!(!app.wallet.positions.contains_key("FPT"));
    assert!(app.wallet.positions.contains_key("VCB"));

    // Switch to a brand new empty story save -> loads VIFC $500k crash demo portfolio
    app.apply_story(Some((12, Vec::new())));
    assert!(!app.locked);
    assert_eq!(app.wallet.cash_vnd, 0);
    assert_eq!(app.wallet.positions.len(), 3);
    assert_eq!(app.wallet.holdings_cost_vnd(), 500_000_000);
    assert!(app.wallet.positions.contains_key("VIC"));
    assert!(app.wallet.positions.contains_key("FPT"));
    assert!(app.wallet.positions.contains_key("CMG"));

    // Check loss percentages on verified Dec 25, 2026 prices
    let fpt_loss = 100.0
        * app.wallet.positions["FPT"]
            .unrealized_pnl_vnd(app.feed.quote("FPT").unwrap().price_vnd.unwrap())
            .unwrap() as f64
        / app.wallet.positions["FPT"].cost_vnd as f64;
    let cmg_loss = 100.0
        * app.wallet.positions["CMG"]
            .unrealized_pnl_vnd(app.feed.quote("CMG").unwrap().price_vnd.unwrap())
            .unwrap() as f64
        / app.wallet.positions["CMG"].cost_vnd as f64;
    let vic_loss = 100.0
        * app.wallet.positions["VIC"]
            .unrealized_pnl_vnd(app.feed.quote("VIC").unwrap().price_vnd.unwrap())
            .unwrap() as f64
        / app.wallet.positions["VIC"].cost_vnd as f64;
    assert!((fpt_loss - -55.01).abs() < 0.1, "FPT loss={fpt_loss}");
    assert!((-45.0..-35.0).contains(&cmg_loss), "CMG loss={cmg_loss}");
    assert!((-40.0..-30.0).contains(&vic_loss), "VIC loss={vic_loss}");

    // Demo portfolio roundtrips cleanly through VNS2 snapshot encoding
    let demo_blob = crate::storage::snapshot::encode(&dir.0, &app.wallet).unwrap();
    assert_eq!(
        crate::storage::snapshot::decode(&dir.0, &demo_blob).unwrap(),
        app.wallet
    );

    // Reload story A -> intact
    app.apply_story(Some((13, blob_a)));
    assert_eq!(app.wallet, story_a);
}
