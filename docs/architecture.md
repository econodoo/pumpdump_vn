# VN Stocks Architecture

VN Stocks adapts the modular boundaries of [Pump & Dump](https://github.com/cursssed/PumpDump) for offline Vietnamese VN30 stock trading in VND.

| Area | Entry points | Responsibility |
| --- | --- | --- |
| Providers | [vn30](../src/providers/vn30.rs), [catalog](../src/providers/catalog.rs), [quotes](../src/providers/quotes.rs), [charts](../src/providers/charts.rs), [mod](../src/providers/mod.rs) | `StockProvider` trait + verified offline VN30 dataset (`2026-12-25`), ready for future live providers |
| Domain | [domain](../src/domain/mod.rs), [ledger](../src/domain/ledger.rs) | Exact integer VND cash, whole-share positions, BuckMe currency conversion, P&L, trade & wallet histories |
| App state | [app](../src/app/mod.rs), [navigation](../src/app/navigation.rs), [orders](../src/app/orders.rs), [amount](../src/app/amount.rs), [feed](../src/app/feed.rs), [saves](../src/app/saves.rs) | Screen navigation, search/sector filtering, offline order fills, BuckMe quote validation, story save binding |
| UI (Windows) | [ui](../src/ui/mod.rs), [screens](../src/ui/screens), [canvas](../src/ui/canvas.rs), [theme](../src/ui/theme.rs), [chrome](../src/ui/chrome.rs) | 360×720 GDI+ phone screens for Market, Stock Details, Portfolio, Activity, and Wallet |
| Platform / VISE | [vise](../src/platform/vise/mod.rs), [phone](../src/platform/vise/phone.rs), [handset](../src/platform/vise/handset.rs), [bank](../src/platform/vise/bank.rs), [story](../src/platform/vise/story.rs), [icon](../src/platform/vise/icon.rs) | VISE 1.1 ABI, GTA VI profile `1.0.2.1` handset rendering, XInput/PAD input, BuckMe transfers on script tick |
| Storage | [snapshot](../src/storage/snapshot.rs), [settings](../src/storage/settings.rs) | `VNS2` / `VNST\x01` authenticated envelopes, `.vns` snapshots, `settings.json` (`vndPerUsd` + quick-order presets) |
