#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$(realpath "$0")")/.."

print_help() {
  cat <<-EOF

	Checks that the canister code does not add panicking calls or suppressed lints
	(code standard, rule 6). The counts below are the baseline; lower them when one goes away.

	EOF
}

[[ "${1:-}" != "--help" ]] || {
  print_help
  exit 0
}

SOURCES="src/icrc-factory/src"
MAX_EXPECT=5
MAX_ALLOW=1

# Counts every occurrence, not every matching line; git grep exits 1 when there is none.
count() {
  { git grep -h -o -E "$1" -- "$SOURCES" || true; } | wc -l | tr -d ' '
}

status=0

expect_count="$(count '\.expect\(')"
if ((expect_count > MAX_EXPECT)); then
  echo "ERROR: $expect_count calls to expect() in $SOURCES, the limit is $MAX_EXPECT. Return an error instead."
  status=1
fi

allow_count="$(count '#!?\[(allow|expect)\(')"
if ((allow_count > MAX_ALLOW)); then
  echo "ERROR: $allow_count lint suppressions in $SOURCES, the limit is $MAX_ALLOW. Fix the code instead."
  status=1
fi

exit "$status"
