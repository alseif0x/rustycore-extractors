#!/usr/bin/env bash
# Builds both sides and compares them byte for byte: run.sh NEW_WORK_DIR [CASES_PER_SEED]
# Builds and output stay in NEW_WORK_DIR.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); mkdir "$1"; work=$(cd "$1" && pwd); count=${2:-3000}
(cd "$here/reference" && cargo build --quiet --release --offline --locked --target-dir "$work/target") & rust=$!
(cd "$here/.." && blood build extractor_parity.main -o "$work/blood")
wait "$rust"
reference="$work/target/release/extractor-parity"
seed() {
  local name="$work/$1$2"
  "$reference" pack "$1" "$2" "$count" "$name" "$name.in"
  "$reference" run "$1" "$name.in" "$name.rust"
  "$work/blood" "$1" "$name.in" "$name.blood"
  cmp "$name.rust" "$name.blood"
}
pids=(); for s in 1 2 3 4 5 6 7 8; do seed plans "$s" & pids+=($!); done
for p in "${pids[@]}"; do wait "$p"; done
echo "identical: $((count * 8)) plans"
