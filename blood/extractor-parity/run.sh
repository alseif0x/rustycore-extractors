#!/usr/bin/env bash
# Builds both sides and compares them byte for byte: run.sh NEW_WORK_DIR [CASES_PER_SEED]
# Builds and output stay in NEW_WORK_DIR. The programs only see synthetic files.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); mkdir "$1"; work=$(cd "$1" && pwd); count=${2:-3000}
(cd "$here/reference" && cargo build --quiet --release --offline --locked --target-dir "$work/target") & rust=$!
(cd "$here/../../crates" && cargo build --quiet --release --offline --locked -p forever-extractor --bin forever-extractor --target-dir "$work/target") & program=$!
(cd "$here/.." && blood build extractor_parity.main -o "$work/blood" && blood build extractor_cli.main -o "$work/forever-extractor")
wait "$rust"; wait "$program"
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
pids=(); for s in 1 2 3 4; do
  python3 "$here/commands.py" "$work/target/release/forever-extractor" "$work/forever-extractor" "$work/plans$s.in" "$work/commands$s" "$s" "$count" > "$work/commands$s.txt" & pids+=($!)
done
"$reference" pool 1 "$work/pool"; checked=$((count / 5))
# A package cannot be made inside a Git checkout, so they may need another place.
places=$(mktemp -d "${PACKAGE_DIR:-/tmp}/extractor-parity.XXXXXX"); trap 'rm -rf "$places"' EXIT
packages() {
  local name="$places/$1"; mkdir "$name"
  python3 "$here/packages.py" "$1" "$checked" "$name.in" "$work/pool"
  "$reference" make "$name.in" "$name"
  python3 "$here/packages.py" "$1" "$checked" "$name" "$work/target/release/forever-extractor" "$work/forever-extractor" compare
}
for s in 1 2 3 4; do packages "$s" > "$work/packages$s.txt" & pids+=($!); done
for s in 5 6 7 8; do GEOMETRY=1 packages "$s" > "$work/packages$s.txt" & pids+=($!); done
for p in "${pids[@]}"; do wait "$p"; done
pids=(); for s in 1 2 3 4; do  # Navigation is also made, by both programs under one name.
  python3 "$here/navigation.py" "$s" "$((count / 20))" "$places/navigation$s" "$work/pool" "$reference" "$work/target/release/forever-extractor" "$work/forever-extractor" "$work/target/release/signed" > "$work/navigation$s.txt" & pids+=($!)
done
for p in "${pids[@]}"; do wait "$p"; done
tail -qn1 "$work"/commands[1-4].txt "$work"/packages[1-8].txt "$work"/navigation[1-4].txt
