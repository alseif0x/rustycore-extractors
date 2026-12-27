#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# Compares the Blood port with the Rust crate: run.sh NEW_WORK_DIR NEW_CASE_DIR [WORLDS_PER_SEED [PACKAGES_PER_SEED]]
# Needs `blood` and `cargo` on PATH. Builds and output stay in NEW_WORK_DIR.
# NEW_CASE_DIR holds finished packages, which cannot live inside a Git checkout.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); mkdir "$1"; work=$(cd "$1" && pwd); mkdir "$2"; finished=$(cd "$2" && pwd)
count=${3:-400}; packages=${4:-20}; sealed=$((count * 2))
(cd "$here/reference" && cargo build --quiet --release --offline --locked --target-dir "$work/target") & rust=$!
(cd "$here/.." && blood build navigation_parity.main -o "$work/blood")
wait "$rust"
seed() {
  python3 "$here/cases.py" "$1" "$count" "$work/$1.in"
  "$work/target/release/navigation-parity" "$work/$1.in" "$work/$1.rust"
  "$work/blood" "$work/$1.in" "$work/$1.blood"
  cmp "$work/$1.rust" "$work/$1.blood"
  # Whole packages: both sides change their own copy while they read it.
  "$work/target/release/navigation-parity" pack "$1" "$packages" "$work/r$1" "$work/p$1.in"
  cp -r "$work/r$1" "$work/b$1"; sleep 1
  "$work/target/release/navigation-parity" "$work/p$1.in" "$work/p$1.rust" "$work/r$1"
  "$work/blood" "$work/p$1.in" "$work/p$1.blood" "$work/b$1"
  cmp "$work/p$1.rust" "$work/p$1.blood"
  # Coverage files and finished packages. A relative folder tests that as well.
  "$work/target/release/navigation-parity" seal "$1" "$sealed" "$finished/$1" "$work/s$1.in"
  (cd "$finished" && "$work/target/release/navigation-parity" "$work/s$1.in" "$work/s$1.rust" "$1" sealed)
  (cd "$finished" && "$work/blood" "$work/s$1.in" "$work/s$1.blood" "$1" sealed)
  cmp "$work/s$1.rust" "$work/s$1.blood"
}
pids=(); for s in 1 2 3 4 5 6 7 8; do seed "$s" & pids+=($!); done
for p in "${pids[@]}"; do wait "$p"; done
echo "identical: $((count * 8)) worlds, $((packages * 8)) packages and $((sealed * 8)) finished cases"
