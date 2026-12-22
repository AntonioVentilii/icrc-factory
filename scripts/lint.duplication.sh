#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$(realpath "$0")")/.."

# The threshold in .jscpd.json is today's duplication: copy-paste may shrink, never grow (rule 9).
npx jscpd --config .jscpd.json src
