#!/usr/bin/env bash
set -euo pipefail

# The newest ledger suite releases import a system API that the PocketIC server matching
# pocket-ic 7.0 does not have, so the tests use an older one.
LEDGER_WASM_URL="https://github.com/dfinity/ic/releases/download/ledger-suite-icrc-2025-06-19/ic-icrc1-ledger.wasm.gz"
./scripts/download-immutable.sh "$LEDGER_WASM_URL" target/ic/ic-icrc1-ledger.wasm.gz

RUST_BACKTRACE=1 RUSTFLAGS="-D warnings" cargo test --all-features
