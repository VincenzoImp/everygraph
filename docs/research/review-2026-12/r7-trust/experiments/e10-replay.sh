#!/usr/bin/env bash
# E10: replay every format/ingest fuzz corpus in three builds of its target.
#   fuzz : cargo fuzz default (optimized, debug assertions and overflow checks, ASan), as CI
#   rel  : -O (optimized, no debug assertions, no overflow checks), ASan
#   rel0 : -O -s none (as a user's release build, no sanitizer)
# Usage: e10-replay.sh REPO OUTDIR   (CARGO_TARGET_DIR and CARGO_BUILD_JOBS from the caller)
set -uo pipefail
repo="$1"; out="$2"; mkdir -p "$out"
tc="+$(cat "$repo/tools/nightly-toolchain")"
for arm in fuzz rel rel0; do
  case $arm in fuzz) flags=();; rel) flags=(-O);; rel0) flags=(-O -s none);; esac
  for t in everygraph-format/adjacency everygraph-format/container everygraph-format/columns everygraph-format/hierarchy everygraph-format/egmap everygraph-ingest/text; do
    crate=${t%/*}; target=${t#*/}
    len=8192; case $target in container|hierarchy|egmap) len=65536;; esac
    cd "$repo/crates/$crate" || exit 2
    nice cargo "$tc" fuzz build "${flags[@]}" "$target" >"$out/build-$arm-$target.log" 2>&1 || { echo "$arm $target BUILD-FAILED"; continue; }

    nice cargo "$tc" fuzz run "${flags[@]}" "$target" "fuzz/corpus/$target" -- -runs=0 -malloc_limit_mb=64 -rss_limit_mb=2048 -max_len=$len >"$out/replay-$arm-$target.log" 2>&1
    rc=$?

    done_line=$(grep -E "^Done [0-9]+ runs" "$out/replay-$arm-$target.log" | tail -1)
    echo "$arm $target exit=$rc inputs=$(ls fuzz/corpus/$target | wc -l) '$done_line'"
  done
done
