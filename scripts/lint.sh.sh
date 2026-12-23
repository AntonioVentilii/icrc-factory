#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$(realpath "$0")")/.."

print_help() {
  cat <<-EOF

	Lints bash scripts
	EOF
}

case "${1:-}" in
--help) print_help && exit 0 ;;
"") ./scripts/format.sh.sh --list | xargs -P8 -I{} shellcheck "{}" ;;
*) print_help >&2 && exit 1 ;;
esac
