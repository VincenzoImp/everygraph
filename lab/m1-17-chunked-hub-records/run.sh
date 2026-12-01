#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0 OR MIT
#
# Reproduces every count of lab/m1-17-chunked-hub-records/README.md. Counts of work, not
# times: the machine may be loaded. Stores and the build go under $SCRATCH;
# results/runs.jsonl.gz gets one JSON line per run.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
data=${EVERYGRAPH_DATA:-/home/tux/graphlab/data}
SCRATCH=${SCRATCH:-/home/tux/graphlab/scratch/m1-17}
export CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-6} CARGO_TARGET_DIR=$SCRATCH/target-count
(cd "$here" && cargo build --release)
ch=$CARGO_TARGET_DIR/release/ch
res=$here/results
mkdir -p "$res" "$SCRATCH/stores"
lim() { systemd-run --user --scope -q -p MemoryMax=16G -p MemorySwapMax=0 "$@"; }
# Undirected graphs of five families. The .eg files are those of datasets/README.md; the
# symmetric CSR directories (twitter-sym, sk-2005) have no .eg, so they are encoded here.
declare -A input=(
    [orkut]="--eg $data/com-orkut/com-orkut.eg"
    [friendster]="--eg $data/com-friendster/com-friendster.eg"
    [twitter-sym]="--store $SCRATCH/stores/twitter-sym"
    [sk-2005-sym]="--store $SCRATCH/stores/sk-2005-sym"
    [roadnet-ca]="--eg $data/roadnet-ca/roadnet-ca.eg"
    [europe-osm]="--eg $data/europe-osm/europe-osm.eg"
    [kron-25]="--eg $data/kron-25/kron-25.eg"
    [rmat-20-a570]="--eg $data/rmat-20-a570/rmat-20-a570.eg"
)
declare -A csr=([twitter-sym]=$data/csr/twitter-sym [sk-2005-sym]=$data/sk-2005/csr/sk-sym)
for g in "${!csr[@]}"; do
    [ -f "$SCRATCH/stores/$g/adjacency.data" ] \
        || lim "$ch" encode --csr "${csr[$g]}" --out "$SCRATCH/stores/$g"
done
: > "$res/runs.jsonl"
for g in rmat-20-a570 roadnet-ca europe-osm orkut kron-25 twitter-sym sk-2005-sym friendster; do
    for k in bfs-hub bfs-rand wcc kcore pr; do
        # shellcheck disable=SC2086
        lim "$ch" run --kernel "$k" ${input[$g]} --threads 16 --graph "$g" >> "$res/runs.jsonl" \
            || echo "{\"graph\":\"$g\",\"kernel\":\"$k\",\"failed\":$?}" >> "$res/runs.jsonl"
    done
done
gzip -9 -f "$res/runs.jsonl"
echo done
