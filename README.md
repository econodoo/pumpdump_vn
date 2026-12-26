# VN Stocks 🇻🇳 for GTA VI

**VN Stocks 🇻🇳** is an offline Vietnamese stock trading application for the GTA VI in-game phone, built in Rust as a standalone VISE GameUI plugin (`VNStocks.asi`) based on the open-source [Pump & Dump](https://github.com/cursssed/PumpDump) project.

- **25 verified VN30 blue-chip stocks** from the Ho Chi Minh City Stock Exchange (HOSE) as of **December 25, 2026**
- **100% offline in v0.1** — zero external API calls during gameplay; constant verified closing prices with a clear **Market closed · 2026-12-25** indicator
- **BuckMe integration** — transfer fictional in-game BuckMe USD into VND at a simplified, easy-to-read simulation rate (default **`1 BuckMe USD = 1,000 VND`**, so e.g. `47,100 VND = $47.10` and `44,200 VND = $44.20`, matching standard HOSE board pricing in thousands of VND)
- **Zero conflict with Pump & Dump** — separate app ID (`vnstocks`), crimson-and-gold Vietnam phone icon, separate VISE story save key (`vnstocks.ledger.v1`), separate storage directory (`%LOCALAPPDATA%\VNStocks`), and separate binary (`VNStocks.asi`)

---

## Installation

**Target platform:** Windows x64 · Story Mode · [VODKA](https://github.com/skuza-oss/vodka) · [VISE](https://github.com/letilav0/VISE/releases) 0.9.5+ (with GameUI) · GTA VI profile `1.0.2.1`

1. Close GTA VI and back up your story saves.
2. Ensure **VISE 0.9.5** (or a compatible newer version with GameUI) is installed in the folder containing `vodka.exe`.
3. Download **`VNStocks-v0.1.0-win64.zip`** (or **`VNStocks.asi`**) and verify its checksum against `SHA256SUMS.txt`.
4. Extract **`VNStocks.asi`** into the `plugins` folder next to `vodka.exe` (e.g. `<VODKA>\plugins\VNStocks.asi`).
   - **Do not delete or overwrite `PumpDump.asi`** if you also use Pump & Dump — both plugins can be installed side by side.
5. Launch Story Mode, open Jason or Lucia's in-game phone, and select **VN Stocks 🇻🇳** (check the next app page if your home screen is full).

---

## Controls

VN Stocks reuses the standard GTA VI phone navigation and controller inputs:

| Action | Keyboard | Xbox / PlayStation |
| --- | :---: | :---: |
| Navigate tabs / lists / trade side | Arrow keys | D-pad |
| Confirm / Open / Place order | Shift or Enter | A / Cross |
| Back / Clear filter / Close | R | B / Circle |
| Exit from any screen | Hold R (1s) | Hold B / Circle (1s) |
| Cycle sector filter (Market) / Toggle Transfer & History (Wallet) | Tab | RB / R1 (LB / L1 reverse) |
| Search stocks (Market) / Exact USD amount (Wallet) / Shares vs % (Details) | Space | Y / Triangle |
| Type search query (when Search is open) | A–Z, Backspace | ↑ ↓ letter, → add, ← delete |
| Type exact BuckMe USD (when Wallet editor is open) | 0–9, Backspace | ← → digit place, ↑ ↓ value |

---

## Screens

1. **Market** — Browse all 25 verified VN30 stocks with VND closing prices, daily % change, sector filter (`Tab` / `RB`), search (`Space` / `Y`), and a **Closed · 2026-12-25** indicator.
2. **Stock Details** — Full company name, ticker, sector, verified VND closing price, reference vs close chart, open position summary (if owned), and **Buy** / **Sell** buttons (switchable between whole share presets and % of cash/position).
3. **Portfolio** — Total portfolio value (VND), available cash (VND), unrealized + realized P&L (VND), and shares owned per stock.
4. **Activity** — Lifetime realized P&L in VND, win rate, stock trade history (last 500 fills), and quick order presets.
5. **Wallet** — Configurable BuckMe simulation exchange rate (default `$1 = 1,000 VND`, so `1k VND = $1`), **Deposit from BuckMe** (`BuckMe → VND`), **Withdraw to BuckMe** (`VND → BuckMe`), exact whole-dollar editor, and **Transaction History** (last 200 deposits & withdrawals).

---

## Verified VN30 Stocks (Closing Prices — December 25, 2026)

All 25 stocks below were verified as VN30 constituents (HOSE H2 2026 review, effective August 3, 2026) and their December 25, 2026 closing prices were cross-verified across **VNDirect Finfo API** and **CafeF PriceHistory**. Prices display in readable USD using `$1 = 1,000 VND` alongside the exact VND closing price.

| Ticker | Company Name | Sector | Price ($1 = 1k VND) | Close (VND) | Day Change | Date |
| --- | --- | --- | ---: | ---: | ---: | --- |
| `VIC` | Vingroup Joint Stock Company | Real Estate | $236.80 | 236,800 VND | +0.34% | 2026-12-25 |
| `VHM` | Vinhomes Joint Stock Company | Real Estate | $50.50 | 50,500 VND | +1.00% | 2026-12-25 |
| `VCB` | Joint Stock Commercial Bank for Foreign Trade of Vietnam | Banks | $43.95 | 43,950 VND | -0.23% | 2026-12-25 |
| `CTG` | Vietnam Joint Stock Commercial Bank for Industry and Trade | Banks | $28.40 | 28,400 VND | +2.16% | 2026-12-25 |
| `BID` | Joint Stock Commercial Bank for Investment and Development of Vietnam | Banks | $23.00 | 23,000 VND | -0.22% | 2026-12-25 |
| `TCB` | Vietnam Technological and Commercial Joint Stock Bank | Banks | $18.30 | 18,300 VND | -2.40% | 2026-12-25 |
| `VPB` | Vietnam Prosperity Joint Stock Commercial Bank | Banks | $18.00 | 18,000 VND | -1.64% | 2026-12-25 |
| `MBB` | Military Commercial Joint Stock Bank | Banks | $17.25 | 17,250 VND | +0.29% | 2026-12-25 |
| `VPL` | Vinpearl Joint Stock Company | Travel & Leisure | $91.10 | 91,100 VND | -3.80% | 2026-12-25 |
| `GAS` | PetroVietnam Gas Joint Stock Corporation | Utilities | $67.30 | 67,300 VND | -1.03% | 2026-12-25 |
| `MCH` | Masan Consumer Corporation | Food & Beverage | $118.00 | 118,000 VND | -2.48% | 2026-12-25 |
| `HPG` | Hoa Phat Group Joint Stock Company | Basic Resources | $18.35 | 18,350 VND | +0.27% | 2026-12-25 |
| `HDB` | Ho Chi Minh City Development Joint Stock Commercial Bank | Banks | $20.20 | 20,200 VND | -0.25% | 2026-12-25 |
| `STB` | Saigon Thuong Tin Commercial Joint Stock Bank | Banks | $68.00 | 68,000 VND | +3.03% | 2026-12-25 |
| `VNM` | Vietnam Dairy Products Joint Stock Company | Food & Beverage | $53.20 | 53,200 VND | -1.30% | 2026-12-25 |
| `ACB` | Asia Commercial Joint Stock Bank | Banks | $18.55 | 18,550 VND | +1.09% | 2026-12-25 |
| `VJC` | VietJet Aviation Joint Stock Company | Travel & Leisure | $139.80 | 139,800 VND | +0.22% | 2026-12-25 |
| `GVR` | Vietnam Rubber Group - Joint Stock Company | Chemicals | $25.10 | 25,100 VND | -0.20% | 2026-12-25 |
| `MWG` | Mobile World Investment Corporation | Retail | $65.00 | 65,000 VND | +1.25% | 2026-12-25 |
| `LPB` | Fortune Vietnam Joint Stock Commercial Bank | Banks | $31.80 | 31,800 VND | +0.63% | 2026-12-25 |
| `BSR` | Binh Son Refining and Petrochemical Joint Stock Company | Oil & Gas | $18.90 | 18,900 VND | +1.34% | 2026-12-25 |
| `FPT` | FPT Corporation | Technology | $47.10 | 47,100 VND | +3.52% | 2026-12-25 |
| `MSN` | Masan Group Corporation | Food & Beverage | $61.10 | 61,100 VND | +0.99% | 2026-12-25 |
| `SHB` | Saigon - Hanoi Commercial Joint Stock Bank | Banks | $10.20 | 10,200 VND | -0.97% | 2026-12-25 |
| `VIB` | Vietnam International Commercial Joint Stock Bank | Banks | $12.95 | 12,950 VND | +2.37% | 2026-12-25 |

---

## Configuration & Story Saves

- **Data directory:** `%LOCALAPPDATA%\VNStocks`
- **Settings file:** `%LOCALAPPDATA%\VNStocks\settings.json`
  - Edit `"vndPerUsd"` (valid range `100`–`1,000,000`, default `1000` so `1,000 VND = $1.00`, e.g. `44,200 VND = $44.20`) to customize the simulation BuckMe USD to VND exchange rate.
- **Story save isolation:** Ledgers are bound to VISE story save generations under key `vnstocks.ledger.v1`, encrypted with a local `wallet.key` (`XChaCha20-Poly1305`, envelope `VNS2`), with large histories stored in `%LOCALAPPDATA%\VNStocks\snapshots\*.vns`. Back up `wallet.key` and `snapshots` alongside your GTA VI saves.
- **Logs:** `%LOCALAPPDATA%\VNStocks\VNStocks.log`

---

## Building from Source

```bash
# Run cross-platform unit tests
cargo test --release --lib

# Build Windows x64 VNStocks.asi (requires x86_64-pc-windows-gnu target + MinGW-w64)
bash build.sh release
```

The compiled plugin is written to `dist/VNStocks.asi` and `build/VNStocks.asi`.

---

## Credits & Licenses

VN Stocks is forked from and built upon [Pump & Dump](https://github.com/cursssed/PumpDump) by Astolpho Sylvain (`cursssed`), licensed under the MIT License. All original notices and dependency licenses are preserved:

- [LICENSE](LICENSE) (MIT — Pump & Dump & VN Stocks)
- [PHONE-KIT-LICENSE](PHONE-KIT-LICENSE) (MIT — Phone Kit by `dazacode`)
- [VISE-LICENSE](VISE-LICENSE) (MIT — VISE by `letilav0`)
- [VODKA-LICENSE](VODKA-LICENSE) (GPL-3.0 — VODKA)
