# aVIary Registry Submission Guide (`vn-stocks`)

> **Status:** Prepared locally for submission. **Not yet submitted to or accepted by `CrumbleCode/aVIary-registry`.** Registry inclusion requires publishing your public GitHub repository & release and passing curator review.

## Pre-Submission Checklist

1. **Repository & Release:** Published at <https://github.com/econodoo/pumpdump_vn> under the MIT license (preserving `LICENSE`, `PHONE-KIT-LICENSE`, `VISE-LICENSE`, and `VODKA-LICENSE`), with release `v0.1.0` hosting:
   - `VNStocks-v0.1.0-win64.zip`
   - `VNStocks.asi`
   - `SHA256SUMS.txt`
2. **Verify checksums if rebuilt:** If `VNStocks-v0.1.0-win64.zip` is rebuilt later, update `versions[0].asset.sha256` and `versions[0].asset.size` in `aviary/vn-stocks.json` to match the published ZIP asset exactly.
4. **Verify in-game on VODKA + VISE 0.9.5+** before requesting a curator to mark `"vodka": "works"` (keep `"untested"` until verified in-game).
5. **Submit to `CrumbleCode/aVIary-registry`**:
   - **Option A (Recommended by aVIary):** Open a **Submit a mod** issue on <https://github.com/CrumbleCode/aVIary-registry/issues/new/choose> pointing to your repository and `v0.1.0` release.
   - **Option B (Pull Request):** Fork `CrumbleCode/aVIary-registry`, copy `aviary/vn-stocks.json` to `mods/vn-stocks.json`, and open a Pull Request. CI validates the schema, downloads the release ZIP, verifies its SHA-256, and checks that no files conflict with `PumpDump.asi`.

## Conflict & Coexistence Notes

- Installs only `VNStocks.asi` into `{exe}/plugins/` — does **not** touch or overwrite `PumpDump.asi`.
- Uses a distinct aVIary mod ID (`vn-stocks`), distinct VISE tile ID (`vnstocks`), distinct story save blob (`vnstocks.ledger.v1`), and distinct data directory (`%LOCALAPPDATA%\VNStocks`).
