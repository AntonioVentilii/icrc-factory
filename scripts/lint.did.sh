#!/usr/bin/env bash
set -euo pipefail

print_help() {
  cat <<-EOF

	Checks that the candid file adheres to our policies.

	EOF
}

[[ "${1:-}" != "--help" ]] || {
  print_help
  exit 0
}

CANDID_FILE="$(jq -re '.canisters["icrc-factory"].candid' dfx.json)"

if git grep -nwE 'Result(_[0-9]+)?' "$CANDID_FILE"; then
  echo "ERROR: $CANDID_FILE should not contain Result or Result_[0-9]."
  echo "       Please define custom Result types with specific names."
  exit 1
fi
