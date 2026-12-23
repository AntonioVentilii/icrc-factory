#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$(realpath "$0")")/.."

./scripts/build.factory.sh

did=src/icrc-factory/icrc-factory.did
candid-extractor target/wasm32-unknown-unknown/release/icrc_factory.wasm >"$did"
npx prettier --write "$did"
