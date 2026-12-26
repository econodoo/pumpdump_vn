use super::*;
use crate::domain::DEFAULT_VND_PER_USD;

fn sample_stock(ticker: &str, price_vnd: Option<i64>) -> Stock {
    Stock {
        ticker: ticker.into(),
        name: ticker.into(),
        company_name: format!("{ticker} Corporation"),
        price_vnd,
        reference_price_vnd: price_vnd,
        change_pct: 0.0,
        price_date: "2026-12-25".into(),
        currency: "VND".into(),
        sector: "Technology".into(),
    }
}

#[test]
fn buying_and_selling_shares_exact_vnd() {
    let mut ledger = Ledger::default();
    let fpt = sample_stock("FPT", Some(47_100));

    // Deposit $2,500 BuckMe = 2,500,000 VND at default 1,000 VND/USD
    assert_eq!(
        ledger.deposit_from_buckme(2_500, DEFAULT_VND_PER_USD, 1),
        Some(2_500_000)
    );
    assert_eq!(ledger.cash_vnd, 2_500_000);

    // Buy 20 shares of FPT at 47,100 VND = 942,000 VND
    assert!(ledger.buy_shares(&fpt, 20, 2));
    assert_eq!(ledger.cash_vnd, 1_558_000);
    assert_eq!(ledger.positions["FPT"].shares, 20);
    assert_eq!(ledger.positions["FPT"].cost_vnd, 942_000);

    // Sell 8 shares at same price -> proceeds 376,800 VND, PnL = 0
    assert!(ledger.sell_shares(&fpt, 8, 3));
    assert_eq!(ledger.cash_vnd, 1_934_800);
    assert_eq!(ledger.positions["FPT"].shares, 12);
    assert_eq!(ledger.positions["FPT"].cost_vnd, 565_200);
    assert_eq!(ledger.realized_pnl_vnd, 0);

    // Sell remaining 12 shares -> cash returns to exact 2,500,000 VND
    assert!(ledger.sell_shares(&fpt, 12, 4));
    assert_eq!(ledger.cash_vnd, 2_500_000);
    assert!(ledger.positions.is_empty());
    assert_eq!(ledger.realized_pnl_vnd, 0);
}

#[test]
fn insufficient_funds_and_oversell_are_rejected() {
    let mut ledger = Ledger::default();
    let vic = sample_stock("VIC", Some(236_800));
    ledger.cash_vnd = 200_000;

    // Cannot buy 1 share of VIC (costs 236,800 > 200,000)
    assert!(!ledger.buy_shares(&vic, 1, 1));
    assert_eq!(ledger.cash_vnd, 200_000);
    assert!(ledger.positions.is_empty());

    // Cannot buy 0 shares
    assert!(!ledger.buy_shares(&vic, 0, 1));

    // Deposit enough for 1 share
    ledger.cash_vnd = 236_800;
    assert!(ledger.buy_shares(&vic, 1, 2));
    assert_eq!(ledger.cash_vnd, 0);

    // Cannot sell 2 shares when only 1 is owned
    assert!(!ledger.sell_shares(&vic, 2, 3));
    assert_eq!(ledger.positions["VIC"].shares, 1);
}

#[test]
fn missing_market_data_cannot_be_traded() {
    let mut ledger = Ledger::default();
    ledger.cash_vnd = 10_000_000;

    let missing = sample_stock("UNK", None);
    let zero = sample_stock("ZERO", Some(0));
    let negative = sample_stock("NEG", Some(-100));

    assert!(!missing.is_tradable());
    assert!(!ledger.buy_shares(&missing, 1, 1));
    assert!(!ledger.buy_shares(&zero, 1, 1));
    assert!(!ledger.buy_shares(&negative, 1, 1));
    assert_eq!(ledger.cash_vnd, 10_000_000);
    assert!(ledger.positions.is_empty());
}

#[test]
fn currency_conversion_and_rounding_cannot_create_money() {
    let mut ledger = Ledger::default();
    let rate = DEFAULT_VND_PER_USD; // 1,000 VND / USD (44,200 VND = $44.20)

    // Deposit $1 -> 1,000 VND, withdraw $1 -> 0 VND
    assert_eq!(ledger.deposit_from_buckme(1, rate, 1), Some(1_000));
    assert_eq!(ledger.max_withdrawable_usd(rate), 1);
    assert_eq!(ledger.withdraw_to_buckme(1, rate, 2), Some(1_000));
    assert_eq!(ledger.cash_vnd, 0);

    // 44,200 VND ($44.20) can only withdraw $44 (44,000 VND), leaving 200 VND ($0.20)
    ledger.cash_vnd = 44_200;
    assert_eq!(ledger.max_withdrawable_usd(rate), 44);
    assert_eq!(ledger.withdraw_to_buckme(45, rate, 3), None);
    assert_eq!(ledger.withdraw_to_buckme(44, rate, 4), Some(44_000));
    assert_eq!(ledger.cash_vnd, 200);
    assert_eq!(ledger.max_withdrawable_usd(rate), 0);
    assert_eq!(ledger.withdraw_to_buckme(1, rate, 5), None);

    // Repeated buy/sell cycles with odd share prices never create a single VND
    ledger.cash_vnd = 1_000_000;
    let hpg = sample_stock("HPG", Some(18_350));
    let shb = sample_stock("SHB", Some(10_200));
    for t in 0..50u64 {
        assert!(ledger.buy_shares(&hpg, 3, t * 4));
        assert!(ledger.buy_shares(&shb, 7, t * 4 + 1));
        assert!(ledger.sell_shares(&hpg, 1, t * 4 + 2));
        assert!(ledger.sell_shares(&hpg, 2, t * 4 + 3));
        assert!(ledger.sell_shares(&shb, 7, t * 4 + 4));
    }
    assert_eq!(ledger.cash_vnd, 1_000_000);
    assert_eq!(ledger.realized_pnl_vnd, 0);
}

#[test]
fn portfolio_calculations_and_pnl() {
    let mut ledger = Ledger::default();
    ledger.cash_vnd = 5_000_000;

    let fpt_buy = sample_stock("FPT", Some(47_100));
    let vcb_buy = sample_stock("VCB", Some(43_950));
    assert!(ledger.buy_shares(&fpt_buy, 10, 1)); // cost 471,000
    assert!(ledger.buy_shares(&vcb_buy, 20, 2)); // cost 879,000
    assert_eq!(ledger.cash_vnd, 3_650_000);

    // Simulate updated prices in a future release
    let mut prices = BTreeMap::new();
    prices.insert("FPT".into(), sample_stock("FPT", Some(50_000))); // +29,000 unrealized
    prices.insert("VCB".into(), sample_stock("VCB", Some(42_950))); // -20,000 unrealized

    // Holdings value = 500,000 + 859,000 = 1,359,000 VND
    assert_eq!(ledger.holdings_value_vnd(&prices), 1_359_000);
    assert_eq!(ledger.holdings_cost_vnd(), 1_350_000);
    // Total portfolio = 3,650,000 + 1,359,000 = 5,009,000 VND
    assert_eq!(ledger.total_portfolio_value_vnd(&prices), 5_009_000);
    // Net unrealized P&L = +9,000 VND
    assert_eq!(ledger.unrealized_pnl_vnd(&prices), 9_000);

    // Partial sell of FPT at 50,000 realizes +14,500 VND on 5 shares
    assert!(ledger.sell_shares(&prices["FPT"], 5, 3));
    assert_eq!(ledger.realized_pnl_vnd, 14_500);
    assert_eq!(ledger.positions["FPT"].shares, 5);
    assert_eq!(ledger.positions["FPT"].cost_vnd, 235_500);
}

#[test]
fn json_roundtrip_and_malformed_rejection() {
    let mut ledger = Ledger::default();
    ledger.deposit_from_buckme(1_000, DEFAULT_VND_PER_USD, 10);
    let mwg = sample_stock("MWG", Some(65_000));
    assert!(ledger.buy_shares(&mwg, 5, 11));
    assert!(ledger.sell_shares(&mwg, 2, 12));

    let json = serde_json::to_value(&ledger).unwrap();
    let restored = Ledger::from_json(&json).unwrap();
    assert_eq!(restored, ledger);

    for bad in [
        r#"{"cashVnd":-1,"realizedPnlVnd":0,"positions":{},"history":[]}"#,
        r#"{"cashVnd":0,"realizedPnlVnd":0,"positions":{"FPT":{"ticker":"FPT","shares":0,"costVnd":0}},"history":[]}"#,
        r#"{"cashVnd":0,"realizedPnlVnd":0,"positions":{"FPT":{"ticker":"VCB","shares":1,"costVnd":100}},"history":[]}"#,
        r#"{"cashVnd":0,"realizedPnlVnd":0,"positions":{},"history":[{"ticker":"FPT","buy":true,"shares":1,"priceVnd":100,"totalVnd":100,"pnlVnd":5,"time":1}]}"#,
    ] {
        assert!(Ledger::from_json(&serde_json::from_str(bad).unwrap()).is_none());
    }
}

#[test]
fn history_rollover_preserves_realized_pnl() {
    let mut ledger = Ledger::default();
    ledger.cash_vnd = 100_000_000;
    let buy_stock = sample_stock("ACB", Some(18_550));
    let sell_stock = sample_stock("ACB", Some(19_000));
    for n in 0..=(HISTORY_LIMIT / 2) as u64 {
        assert!(ledger.buy_shares(&buy_stock, 1, n * 2));
        assert!(ledger.sell_shares(&sell_stock, 1, n * 2 + 1));
    }
    assert_eq!(ledger.history.len(), HISTORY_LIMIT);
    let expected_pnl = ((HISTORY_LIMIT / 2) as i64 + 1) * (19_000 - 18_550);
    assert_eq!(ledger.realized_pnl_vnd, expected_pnl);
    assert_eq!(ledger.cash_vnd - 100_000_000, expected_pnl);
}
