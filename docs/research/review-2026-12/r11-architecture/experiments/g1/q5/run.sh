#!/bin/bash
# G1 question 5 (r5 E1 on new graphs): three arms (raw CSR, EF index, flat index) in one
# process, order rotated by round; 3 processes x 2 in-process rounds per graph.
set -u
B=/home/tux/graphlab/scratch/g1/bin/pq_bench_flat
OUT=/home/tux/graphlab/scratch/g1/q5/raw
mkdir -p $OUT
load() { cut -d' ' -f1-3 /proc/loadavg; }
for spec in europe-osm:/home/tux/graphlab/data/europe-osm/csr:8G sk-sym:/home/tux/graphlab/data/sk-2005/csr/sk-sym:32G; do
  IFS=: read -r g d lim <<< "$spec"
  for r in 0 1 2; do
    echo "$(date -u +%FT%TZ) $g round $r load_before $(load)" >> $OUT/rounds.log
    systemd-run --user --scope -q -p MemoryMax=$lim -p MemorySwapMax=0 \
      $B --graph $d --queries 20000 --rounds 2 --rotate $r --threads 16 \
      > $OUT/$g-r$r.jsonl 2> $OUT/$g-r$r.err
    echo "$(date -u +%FT%TZ) $g round $r exit $? load_after $(load)" >> $OUT/rounds.log
  done
done
echo "$(date -u +%FT%TZ) done" >> $OUT/rounds.log
