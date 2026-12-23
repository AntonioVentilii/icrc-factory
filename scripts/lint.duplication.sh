#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$(realpath "$0")")/.."

# The threshold in .jscpd.json is today's duplication rounded up: it is a percentage, so it also moves
# when other code shrinks.
npx jscpd --config .jscpd.json src
