# Changelog

All notable changes to **VIFC (VN Stocks)** for GTA VI are documented in this file.

## [0.1.3] - 2026-12-26

### Changed

- **Renamed app to `VIFC`** (Vietnam International Financial Center) and removed Unicode emoji/missing glyphs (`🇻🇳`, `★`, `₫`) that rendered as rectangles in Windows GDI+ `Segoe UI`.
- **Added `CMG` (CMC Corporation, HOSE)** with verified December 25, 2026 closing price (`19,000 VND` / `$19.00`, `-6.63%`) and 24-day verified OHLC candlesticks (`2026-11-23` through `2026-12-25`).
- **Pre-seeded $500,000 Crash Portfolio on fresh VIFC saves (`vifc.ledger.v1`)**:
  - `FPT`: 2,400 shares @ `$104.70` (`$251,280` invested -> `$113,040` now, **`-55.0%`**)
  - `CMG`: 4,000 shares @ `$32.18` (`$128,720` invested -> `$76,000` now, **`-41.0%`**)
  - `VIC`: 320 shares @ `$375.00` (`$120,000` invested -> `$75,776` now, **`-36.9%`**)
  - Total original investment: **`$500,000.00`** -> **`$264,816.00`** (**`-$235,184.00` / `-47.0%`** unrealized P&L).
- Portfolio summary card now shows overall P&L `%` and original `Cost` alongside `Cash`.

## [0.1.2] - 2026-12-26

### Added

- **24-Day Real OHLC Candlestick Charts (`src/providers/vn30_candles.rs`)**: Bundled 24 verified daily HOSE candlesticks (`2026-11-23` through `2026-12-25`) for all 25 VN30 stocks (still 100% offline during gameplay).
- **Japanese Candlestick Renderer (`src/ui/price_chart.rs`)**: Stock Details now renders green/red daily candles with wicks, High/Low range labels, dashed close line, and last-session O/H/L summary.
- **Red & Green Prices + Sparklines**: Market list now shows 24-day mini trend sparklines and colors prices & daily change badges in green/red; Stock Details displays colored price, dollar delta (`+$1.60` / `−$0.45`), and daily `%` change pill.

## [0.1.1] - 2026-12-26

### Fixed

- Fixed Back / Exit (`B` / `Circle` / `R`) not responding in-game because `VK_R` (`82`) was accidentally filtered out by the `A`–`Z` search-typing check in the runtime loop.
- Added `Esc` (`VK_ESCAPE`) as a keyboard Back / Exit alias.

## [0.1.0] - 2026-12-26

### Added

- **VN Stocks 🇻🇳** standalone GTA VI in-game phone application forked from [Pump & Dump](https://github.com/cursssed/PumpDump) with distinct app ID (`vnstocks`), phone icon (crimson & gold star with trend badge), VISE story save key (`vnstocks.ledger.v1`), snapshot envelope (`VNS2` / `VNST`), storage directory (`%LOCALAPPDATA%\VNStocks`), and plugin binary (`VNStocks.asi`) so it runs alongside Pump & Dump without conflicts.
- **Offline VN30 Market Provider (`src/providers/vn30.rs`)**:
  - 25 verified VN30 constituent stocks from HOSE as of **December 25, 2026**: `VIC`, `VHM`, `VCB`, `CTG`, `BID`, `TCB`, `VPB`, `MBB`, `VPL`, `GAS`, `MCH`, `HPG`, `HDB`, `STB`, `VNM`, `ACB`, `VJC`, `GVR`, `MWG`, `LPB`, `BSR`, `FPT`, `MSN`, `SHB`, `VIB`.
  - Verified closing prices in VND (cross-checked against VNDirect Finfo API and CafeF PriceHistory for `2026-12-25`), official company names, sectors, currency (`VND`), and reference close changes.
  - Strict missing-price protection: any stock without a verified positive closing price is marked unavailable for trading.
  - Modular `StockProvider` trait architecture ready for future live market providers without external API calls during v0.1 gameplay.
- **Exact Integer VND Accounting & BuckMe Integration**:
  - Preserved Pump & Dump's VISE BuckMe wallet integration (including VISE 0.9.5 split-balance fallback and story-generation safety checks).
  - Configurable simulation exchange rate (`vndPerUsd` in `settings.json`, default `1 BuckMe USD = 1,000 VND` so prices display cleanly as `$47.10` for `47,100 VND`).
  - Exact integer VND cash and whole-share math prevents money creation via rounding errors.
  - Per-story save isolation with authenticated `XChaCha20-Poly1305` envelopes and external `.vns` snapshots.
- **In-Game Phone Interface (VISE GameUI + GDI+ 360×720)**:
  - **Market**: All 25 VN30 stocks in VND, sector filter (`Tab` / `RB` / `LB`), ticker/name search (`Space` / `Y`), and clear `Market closed · 2026-12-25` indicator.
  - **Stock Details**: Company name, ticker, sector, verified closing price in VND, reference vs close chart, open position summary, and Buy / Sell controls (Shares or %).
  - **Portfolio**: Available cash (VND), shares owned per position, total portfolio value, and unrealized/realized P&L.
  - **Activity**: Realized P&L in VND, win rate, trade history, and quick order presets.
  - **Wallet**: Deposit from BuckMe, withdraw to BuckMe, exact USD editor, and BuckMe deposit/withdrawal transaction history.

### Removed

- Removed cryptocurrency, memecoin, Solana xStocks, and external HTTP price-fetching screens/modules from this fork.
