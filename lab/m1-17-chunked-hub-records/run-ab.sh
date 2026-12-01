#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0 OR MIT
#
# The timed comparison of lab/m1-17-chunked-hub-records/README.md: storage arms
# interleaved in one process per graph and arm set (`ch ab`). Exploratory times: the
# machine may be loaded, so only ratios between arms of the same round are read. Needs
# the stores that run.sh encodes. results/ab.jsonl gets one JSON line per run.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
data=${EVERYGRAPH_DATA:-/home/tux/graphlab/data}
SCRATCH=${SCRATCH:-/home/tux/graphlab/scratch/m1-17}
export CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-6} CARGO_TARGET_DIR=$SCRATCH/target-ab
(cd "$here" && cargo build --release --no-default-features)
ch=$CARGO_TARGET_DIR/release/ch
out=$here/results/ab.jsonl
: > "$out"
lim() { systemd-run --user --scope -q -p MemoryMax=16G -p MemorySwapMax=0 "$@"; }
# At one thread chunks cannot add parallelism: those runs show their cost alone.
# PageRank and k-core are left out there (minutes per run).
k16=bfs-hub,bfs-rand,hop3,kcore,pr,forward,common,hubs
k1=bfs-rand,hop3,forward,common,hubs
one() { # input name arms
    # shellcheck disable=SC2086
    lim "$ch" ab $1 --graph "$2" --arms "$3" --kernels "$k16" --threads 16 --rounds 5 >> "$out"
    # shellcheck disable=SC2086
    lim "$ch" ab $1 --graph "$2" --arms "$3" --kernels "$k1" --threads 1 --rounds 3 >> "$out"
}
tw="--store $SCRATCH/stores/twitter-sym"
one "$tw" twitter-sym base,chunked-1024,resident-1024
one "$tw" twitter-sym base,chunked-256,chunked-4096,resident-4096
one "--store $SCRATCH/stores/sk-2005-sym" sk-2005-sym base,chunked-1024,resident-1024
# Friendster: no list above 5,214 entries, and the chunks of lists above 256 (45% of
# the entries) do not fit beside the 10.4 GB store in 16 GB: C = 1,024 only.
one "--eg $data/com-friendster/com-friendster.eg" friendster base,chunked-1024,resident-1024
echo done
