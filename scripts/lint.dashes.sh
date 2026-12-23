#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$(realpath "$0")")/.."

print_help() {
  cat <<-EOF

	Checks the dash rule of the code standard (rule 14): no em dash, and no en dash used as a
	break between spaces, in any tracked text file. Files that already had some may not add more.

	EOF
}

[[ "${1:-}" != "--help" ]] || {
  print_help
  exit 0
}

baseline() {
  case "$1" in
  README.md) echo 4 ;;
  *) echo 0 ;;
  esac
}

read -r -d '' COUNT_DASHES <<'PERL' || true
$n{$ARGV} += () = /\x{2014}|\s\x{2013}\s/g;
END { print "$_:$n{$_}\n" for grep { $n{$_} } keys %n }
PERL

status=0
while IFS=: read -r file dashes; do
  limit="$(baseline "$file")"
  if ((dashes > limit)); then
    echo "ERROR: $file has $dashes em dashes or spaced en dashes, the limit is $limit."
    status=1
  fi
done < <(git ls-files -z | xargs -0 perl -CSD -ne "$COUNT_DASHES")

exit "$status"
