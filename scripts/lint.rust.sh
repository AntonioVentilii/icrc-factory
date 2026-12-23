#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$(realpath "$0")")/.."

cargo clippy \
  --manifest-path src/icrc-factory/Cargo.toml \
  --locked \
  --target wasm32-unknown-unknown \
  --all-features
