#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
mkdir -p build dist
TARGET="${CARGO_BUILD_TARGET:-x86_64-pc-windows-gnu}"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-target}"

build_plugin() {
  cargo build --release --target "$TARGET"
  cp "$CARGO_TARGET_DIR/$TARGET/release/vnstocks.dll" build/VNStocks.asi
  cp "$CARGO_TARGET_DIR/$TARGET/release/vnstocks.dll" dist/VNStocks.asi
}

case "${1:-release}" in
  release|all)
    build_plugin
    ;;
  test)
    cargo test --release --lib
    build_plugin
    if [[ "$(uname -s)" == MINGW* || "$(uname -s)" == MSYS* || "$(uname -s)" == CYGWIN* ]]; then
      cargo test --release --target "$TARGET" --lib
      mkdir -p build/qa
      rustc --edition 2021 --crate-type cdylib qa/mock_core.rs -o build/qa/vise_core.dll
      rustc --edition 2021 qa/host.rs -o build/qa/host.exe
      (cd build/qa && ./host.exe ../VNStocks.asi)
    else
      cargo test --release --target "$TARGET" --lib --no-run
    fi
    ;;
  *)
    echo "Use release or test"
    exit 2
    ;;
esac
