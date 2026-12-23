#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$(realpath "$0")")/.."

# The newest ledger suite releases import a system API that the PocketIC server matching
# pocket-ic 7.0 does not have, so the tests use an older one.
LEDGER_SUITE_URL="https://github.com/dfinity/ic/releases/download/ledger-suite-icrc-2025-06-19"
for wasm in ic-icrc1-ledger.wasm.gz ic-icrc1-index-ng.wasm.gz; do
  ./scripts/download-immutable.sh "$LEDGER_SUITE_URL/$wasm" "target/ic/$wasm"
done

RUST_BACKTRACE=1 RUSTFLAGS="-D warnings" cargo test --all-features
