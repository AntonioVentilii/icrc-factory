#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$(realpath "$0")")/.."

./scripts/did.sh

npx icp-bindgen --did-file src/icrc-factory/icrc-factory.did --out-dir src/declarations/icrc-factory \
  --actor-disabled --declarations-flat --force
