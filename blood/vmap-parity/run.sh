#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# Compares the Blood port with the Rust crate: run.sh NEW_WORK_DIR [CASES_PER_SEED]
# Needs `blood` and `cargo` on PATH. Builds and output stay in NEW_WORK_DIR.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); mkdir "$1"; work=$(cd "$1" && pwd); count=${2:-3000}; packages=$((count / 3))
(cd "$here/reference" && cargo build --quiet --release --offline --locked --target-dir "$work/target") & rust=$!
(cd "$here/.." && blood build vmap_parity.main -o "$work/blood")
wait "$rust"
seed() {
  python3 "$here/cases.py" "$1" "$count" "$work/$1.in"
  "$work/target/release/vmap-parity" "$work/$1.in" "$work/$1.rust"
  "$work/blood" "$work/$1.in" "$work/$1.blood"
  cmp "$work/$1.rust" "$work/$1.blood"
  # Whole packages: both sides change their own copy while they read it.
  "$work/target/release/vmap-parity" pack "$1" "$packages" "$work/r$1" "$work/p$1.in"
  cp -r "$work/r$1" "$work/b$1"; sleep 1
  "$work/target/release/vmap-parity" "$work/p$1.in" "$work/p$1.rust" "$work/r$1"
  "$work/blood" "$work/p$1.in" "$work/p$1.blood" "$work/b$1"
  cmp "$work/p$1.rust" "$work/p$1.blood"
}
pids=(); for s in 1 2 3 4 5 6 7 8; do seed "$s" & pids+=($!); done
for p in "${pids[@]}"; do wait "$p"; done
echo "identical: $((count * 8)) cases and $((packages * 8)) packages"
