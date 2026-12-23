#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$(realpath "$0")")/.."

print_help() {
  cat <<-EOF

	Checks the dash rule of the code standard (rule 14): no em dash, and no en dash used as a
	break between spaces, in any tracked text file.

	EOF
}

[[ "${1:-}" != "--help" ]] || {
  print_help
  exit 0
}

read -r -d '' COUNT_DASHES <<'PERL' || true
$n{$ARGV} += () = /\x{2014}|\s\x{2013}\s/g;
END { print "$_:$n{$_}\n" for grep { $n{$_} } keys %n }
PERL

found="$(git ls-files -z | xargs -0 perl -0777 -CSD -ne "$COUNT_DASHES")"
if [[ -n "$found" ]]; then
  echo "ERROR: em dashes or spaced en dashes, as file:count:"
  echo "$found"
  exit 1
fi
