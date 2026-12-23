#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$(realpath "$0")")/.."

# The threshold in .jscpd.json leaves room for repeated imports, not for copy-paste (rule 9).
npx jscpd --config .jscpd.json src
