#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# Compares the Blood port with the Rust crate: run.sh NEW_WORK_DIR [CASES_PER_SEED]
# Needs `blood` and `cargo` on PATH. Builds and output stay in NEW_WORK_DIR.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); mkdir "$1"; work=$(cd "$1" && pwd); count=${2:-250}
(cd "$here/reference" && cargo build --quiet --release --offline --locked --target-dir "$work/target")
(cd "$here/.." && blood build terrain_parity.main -o "$work/blood")
seed() {
  python3 "$here/cases.py" "$1" "$count" "$work/$1.in"
  "$work/target/release/terrain-parity" "$work/$1.in" "$work/$1.rust"
  "$work/blood" "$work/$1.in" "$work/$1.blood"
  cmp "$work/$1.rust" "$work/$1.blood"
}
pids=(); for s in 1 2 3 4 5 6; do seed "$s" & pids+=($!); done
for p in "${pids[@]}"; do wait "$p"; done
echo "identical: $((count * 6)) cases"
