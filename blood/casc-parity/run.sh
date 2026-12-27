#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# Compares the Blood port with the Rust crate: run.sh NEW_WORK_DIR NEW_CASE_DIR [CASES_PER_SEED]
# Needs `blood` and `cargo` on PATH. Builds and output stay in NEW_WORK_DIR. NEW_CASE_DIR
# holds the packages; it must lie outside any Git checkout, or no package can be made.
set -euo pipefail
export PYTHONDONTWRITEBYTECODE=1
here=$(cd "$(dirname "$0")" && pwd); mkdir "$1" "$2"; work=$(cd "$1" && pwd); cases=$(cd "$2" && pwd); count=${3:-4000}; clients=$((count / 4)); scripts=$((count / 13)); worlds=$((count / 10))
(cd "$here/reference" && cargo build --quiet --release --offline --locked --target-dir "$work/target") & rust=$!
(cd "$here/.." && blood build casc_parity.main -o "$work/blood")
wait "$rust"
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
  # Whole clients with maps to convert. Nothing is changed, so both read one copy.
  python3 "$here/worlds.py" "$1" "$worlds" "$cases/w$1" "$work/w$1.in"
  "$work/target/release/casc-parity" "$work/w$1.in" "$work/w$1.rust" "$cases/w$1"
  "$work/blood" "$work/w$1.in" "$work/w$1.blood" "$cases/w$1"
  cmp "$work/w$1.rust" "$work/w$1.blood"
  # Whole clients with models to place, and the files they make.
  python3 "$here/collisions.py" "$1" "$worlds" "$cases/m$1" "$work/m$1.in"
  "$work/target/release/casc-parity" "$work/m$1.in" "$work/m$1.rust" "$cases/m$1"
  "$work/blood" "$work/m$1.in" "$work/m$1.blood" "$cases/m$1"
  cmp "$work/m$1.rust" "$work/m$1.blood"
  # Output packages: made, stopped, spoiled, resumed and verified.
  mkdir "$cases/r$1" "$cases/b$1"
  python3 "$here/packages.py" "$1" "$scripts" "$work/p$1.in"
  "$work/target/release/casc-parity" "$work/p$1.in" "$work/p$1.rust" "$cases/r$1"
  "$work/blood" "$work/p$1.in" "$work/p$1.blood" "$cases/b$1"
  cmp "$work/p$1.rust" "$work/p$1.blood"
  diff -r --no-dereference "$cases/r$1" "$cases/b$1"
}
pids=(); for s in 1 2 3 4 5 6 7 8; do seed "$s" & pids+=($!); done
for p in "${pids[@]}"; do wait "$p"; done
echo "identical: $((count * 8)) cases, $((clients * 8)) clients, $((worlds * 16)) worlds and $((scripts * 8)) packages"
