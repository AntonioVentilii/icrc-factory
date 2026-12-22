#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$(realpath "$0")")/.."

print_help() {
  cat <<-EOF

	Checks that no Rust source file grows past the line cap (code standard, rule 9: no god files).
	A file already over the cap at the baseline may not grow; once it shrinks, lower its baseline.

	EOF
}

[[ "${1:-}" != "--help" ]] || {
  print_help
  exit 0
}

MAX_LINES=300

baseline() {
  case "$1" in
  src/icrc-factory/src/lib.rs) echo 363 ;;
  *) echo "$MAX_LINES" ;;
  esac
}

status=0
while read -r file; do
  lines="$(wc -l <"$file" | tr -d ' ')"
  limit="$(baseline "$file")"
  if ((lines > limit)); then
    echo "ERROR: $file has $lines lines, the limit is $limit."
    status=1
  fi
done < <(git ls-files '*.rs')

exit "$status"
