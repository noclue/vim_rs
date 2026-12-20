#!/bin/sh
# Repeatable Phase 2 smoke checks. Run from anywhere.
set -eu

ROOT=$(CDPATH= cd -- "$(dirname "$0")/../.." && pwd)
GEN="$ROOT/vc_auto_build"
CONSUMER="$ROOT/vc_auto"
CARGO="${CARGO:-cargo}"

cd "$GEN"
"$CARGO" run --locked -- --spec data/vcenter.json --out ../vc_auto
"$CARGO" run --locked -- --spec data/vcenter.json --out ../vc_auto --check

cd "$CONSUMER"
if [ ! -f Cargo.lock ]; then
    "$CARGO" generate-lockfile
fi
"$CARGO" test --locked --test models -- --test-threads=1
"$CARGO" test --locked --doc
