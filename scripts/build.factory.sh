#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$(realpath "$0")")/.."
cargo build --locked --target wasm32-unknown-unknown --release -p icrc-factory
