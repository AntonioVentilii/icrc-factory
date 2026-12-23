#!/usr/bin/env bash
set -euxo pipefail
cd "$(dirname "$(realpath "$0")")/.."

time xargs -P8 -I{} bash -c "{}" <<EOF
./scripts/format.cargo.sh
./scripts/format.rust.sh
./scripts/format.sh.sh
EOF
