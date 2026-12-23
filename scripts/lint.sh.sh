#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$(realpath "$0")")/.."

print_help() {
  cat <<-EOF

	Lints bash scripts
	EOF
}

options=(-e SC1090 -e SC1091)

case "${1:-}" in
--help) print_help && exit 0 ;;
"") ./scripts/format.sh.sh --list | xargs -P8 -I{} shellcheck "${options[@]}" "{}" ;;
*) print_help >&2 && exit 1 ;;
esac
