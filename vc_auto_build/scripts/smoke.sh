#!/bin/sh
# Repeatable Phase 3 smoke checks. Run from anywhere.
set -eu

ROOT=$(CDPATH= cd -- "$(dirname "$0")/../.." && pwd)
GEN="$ROOT/vc_auto_build"
CONSUMER="$ROOT/vc_auto"
CARGO="${CARGO:-cargo}"

cd "$GEN"
"$CARGO" test --locked
"$CARGO" run --locked -- --spec data/vcenter.json --out ../vc_auto
"$CARGO" run --locked -- --spec data/vcenter.json --out ../vc_auto --check

cd "$CONSUMER"
"$CARGO" test --locked
"$CARGO" test --locked --all-features
