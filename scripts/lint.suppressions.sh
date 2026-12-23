#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$(realpath "$0")")/.."

print_help() {
  cat <<-EOF

	Checks that the canister code does not add suppressed lints (code standard, rule 6).
	The count below is the baseline; lower it when one goes away.

	EOF
}

[[ "${1:-}" != "--help" ]] || {
  print_help
  exit 0
}

SOURCES="src/icrc-factory/src"
MAX_ALLOW=1

# git grep exits 1 when there is none.
allow_count="$({ git grep -h -o -E '#!?\[(allow|expect)\(' -- "$SOURCES" || true; } | wc -l | tr -d ' ')"
if ((allow_count > MAX_ALLOW)); then
  echo "ERROR: $allow_count lint suppressions in $SOURCES, the limit is $MAX_ALLOW. Fix the code instead."
  exit 1
fi
