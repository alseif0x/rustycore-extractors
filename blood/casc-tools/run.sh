#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# Compares the Blood tools with the Rust ones: run.sh NEW_WORK_DIR NEW_CASE_DIR [CLIENTS_PER_SEED]
# Needs `blood` and `cargo` on PATH. Builds stay in NEW_WORK_DIR. NEW_CASE_DIR must lie
# outside any Git checkout: the tools refuse to write into one.
set -euo pipefail
export PYTHONDONTWRITEBYTECODE=1
here=$(cd "$(dirname "$0")" && pwd); mkdir "$1" "$2"; work=$(cd "$1" && pwd); cases=$(cd "$2" && pwd); count=${3:-150}; mkdir "$work/bin"
tools="db2-extract db2-verify gt-extract gt-verify camera-extract camera-verify package source-probe"; bins=(); pids=()
for t in $tools; do bins+=(--bin "forever-$t"); done
(cd "$here/../.." && cargo build --quiet --release --offline --locked -p forever-casc "${bins[@]}" --target-dir "$work/target") & pids+=($!)
# One `blood` at a time: a newer one stops the older.
(cd "$here/.." && for t in $tools; do e=${t//-/_}; blood build "casc_tools.${e/#package/package_verify}.main" -o "$work/bin/forever-$t" || exit 1; done) & pids+=($!)
for p in "${pids[@]}"; do wait "$p"; done; pids=()
for s in 1 2 3 4 5 6 7 8; do python3 "$here/compare.py" "$s" "$count" "$cases/$s" "$work/target/release" "$work/bin" > "$work/$s.codes" & pids+=($!); python3 "$here/probe.py" "$s" "$count" "$cases/p$s" "$work/target/release" "$work/bin" > "$work/p$s.codes" & pids+=($!); done
for p in "${pids[@]}"; do wait "$p"; done
python3 "$here/../casc-tools/codes.py" "$work"/*.codes
echo "identical: $((count * 16)) clients"
