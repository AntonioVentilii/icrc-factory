#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$(realpath "$0")")/.."
version="$(jq -re .rust.version dev-tools.json)"
cargo +"$version" fmt
