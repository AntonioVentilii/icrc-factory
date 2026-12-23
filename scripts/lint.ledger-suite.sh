#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$(realpath "$0")")/.."

print_help() {
  cat <<-EOF

	Checks that the argument types mirror the ledger suite commit that the factory installs: every link
	to dfinity/ic in the types must use the commit of scripts/set-wasm.sh.

	EOF
}

[[ "${1:-}" != "--help" ]] || {
  print_help
  exit 0
}

commit="$(sed -n 's/^LEDGER_SUITE_COMMIT="\(.*\)"$/\1/p' scripts/set-wasm.sh)"
[[ -n "$commit" ]] || {
  echo "ERROR: no LEDGER_SUITE_COMMIT in scripts/set-wasm.sh."
  exit 1
}

if git grep -n 'github.com/dfinity/ic/blob/' -- src/icrc-factory/src/types/ledger_suite | grep -v "/blob/$commit/"; then
  echo "ERROR: these links are not at commit $commit, see scripts/set-wasm.sh."
  exit 1
fi
