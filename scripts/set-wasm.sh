#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$(realpath "$0")")/.."

# The argument types in src/icrc-factory/src/types/ledger_suite mirror this commit of dfinity/ic.
LEDGER_SUITE_COMMIT="e446c64d99a97e38166be23ff2bfade997d15ff7"

print_help() {
  cat <<-EOF_HELP

	Makes the factory fetch and store a wasm of the ledger suite.

	Usage:
	  $(basename "$0") <ledger|index> <dfx options>

	Example:
	  $(basename "$0") ledger --network juno
	EOF_HELP
}

case "${1:-}" in
ledger) wasm="ic-icrc1-ledger" ;;
index) wasm="ic-icrc1-index-ng" ;;
--help) print_help && exit 0 ;;
*) print_help >&2 && exit 1 ;;
esac

dfx canister call icrc-factory "${@:2}" "set_$1_wasm_from_url" \
  "(\"https://download.dfinity.systems/ic/$LEDGER_SUITE_COMMIT/canisters/$wasm.wasm.gz\")"
