#!/usr/bin/env bash
set -euo pipefail
cargo build --locked --target wasm32-unknown-unknown --release -p icrc-factory
