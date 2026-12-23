#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$(realpath "$0")")/.."

print_help() {
  cat <<-EOF

	Checks that the canister code does not suppress lints (code standard, rule 6).

	EOF
}

[[ "${1:-}" != "--help" ]] || {
  print_help
  exit 0
}

SOURCES="src/icrc-factory/src"

if git grep -n -E '#!?\[(allow|expect)\(' -- "$SOURCES"; then
  echo "ERROR: lint suppressions in $SOURCES. Fix the code instead."
  exit 1
fi
