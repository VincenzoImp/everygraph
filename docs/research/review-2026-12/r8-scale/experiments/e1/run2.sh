#!/bin/bash
# Second part of r8 E1: the round-0 call lost to an argument bug, and PageRank with a
# fixed iteration count (10, no tolerance) on the lifted build.
set -u
E=/home/tux/graphlab/scratch/exp-fsb/e2
OUT=$E/raw
load() { cut -d' ' -f1-3 /proc/loadavg; }
log() { echo "$(date -u +%FT%TZ) $* load $(load)" >> $OUT/rounds.log; }
scope() { lim=$1; shift; systemd-run --user --scope -q -p MemoryMax=$lim -p MemorySwapMax=0 $E/case.sh "$@"; }
tag=pagerank_weight-false_precision-low
log "product lift path29 $tag r0 (rerun) begin"
scope 40G $E/../venv-lift/bin/python -I $E/call.py $E/data/path29.eg pagerank weight=false precision=low 32GB \
  > $OUT/prod-lift-path29-$tag-r0.jsonl 2> $OUT/prod-lift-path29-$tag-r0.err
log "product lift path29 $tag r0 (rerun) end"
for r in 0 1; do
  for call in "pagerank weight=false precision=low max_iter=10 tol=0" "pagerank max_iter=10 tol=0"; do
    tag=$(echo $call | tr ' =' '_-')
    log "product lift path29 $tag r$r begin"
    scope 40G $E/../venv-lift/bin/python -I $E/call.py $E/data/path29.eg $call 32GB \
      > $OUT/prod-lift-path29-$tag-r$r.jsonl 2> $OUT/prod-lift-path29-$tag-r$r.err
    log "product lift path29 $tag r$r end"
  done
done
log done2
