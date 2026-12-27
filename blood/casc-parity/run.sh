#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# Compares the Blood port with the Rust crate: run.sh NEW_WORK_DIR [CASES_PER_SEED]
# Needs `blood` and `cargo` on PATH. Builds and output stay in NEW_WORK_DIR.
set -euo pipefail
export PYTHONDONTWRITEBYTECODE=1
here=$(cd "$(dirname "$0")" && pwd); mkdir "$1"; work=$(cd "$1" && pwd); count=${2:-4000}; clients=$((count / 4))
(cd "$here/reference" && cargo build --quiet --release --offline --locked --target-dir "$work/target")
(cd "$here/.." && blood build casc_parity.main -o "$work/blood")
seed() {
  python3 "$here/cases.py" "$1" "$count" "$work/$1.in"
  "$work/target/release/casc-parity" "$work/$1.in" "$work/$1.rust"
  "$work/blood" "$work/$1.in" "$work/$1.blood"
  cmp "$work/$1.rust" "$work/$1.blood"
  # Whole clients: both sides change their own copy while they read it.
  python3 "$here/clients.py" "$1" "$clients" "$work/r$1" "$work/c$1.in"
  cp -r "$work/r$1" "$work/b$1"
  "$work/target/release/casc-parity" "$work/c$1.in" "$work/c$1.rust" "$work/r$1"
  "$work/blood" "$work/c$1.in" "$work/c$1.blood" "$work/b$1"
  cmp "$work/c$1.rust" "$work/c$1.blood"
}
pids=(); for s in 1 2 3 4 5 6 7 8; do seed "$s" & pids+=($!); done
for p in "${pids[@]}"; do wait "$p"; done
echo "identical: $((count * 8)) cases and $((clients * 8)) clients"
