#!/bin/bash
# r8 E1: (A) lab A/B of per-node state in one allocation vs 1 GiB segments; (B) product
# runs with the segment lift (and main for comparison) on a 2^29-node path; D-01 check.
set -u
E=/home/tux/graphlab/scratch/exp-fsb/e2
B=/home/tux/graphlab/scratch/exp-fsb/bin
OUT=$E/raw
load() { cut -d' ' -f1-3 /proc/loadavg; }
scope() { lim=$1; shift; systemd-run --user --scope -q -p MemoryMax=$lim -p MemorySwapMax=0 $E/case.sh "$@"; }
log() { echo "$(date -u +%FT%TZ) $* load $(load)" >> $OUT/rounds.log; }
log start
for g in uniform path; do
  for order in one,seg seg,one; do
    log "lab $g $order begin"
    scope 40G $B/segstate --graph $g --nodes 536870912 --degree 6 --rounds 4 --iterations 5 \
      --layouts $order --kernels pr,wcc > $OUT/lab-$g-$order.jsonl 2> $OUT/lab-$g-$order.err
    log "lab $g $order end"
  done
done
for l in one seg; do
  log "lab peak $l begin"
  scope 40G $B/segstate --graph uniform --nodes 536870912 --degree 6 --rounds 1 --iterations 1 \
    --layouts $l --kernels pr,wcc > $OUT/lab-peak-$l.jsonl 2> $OUT/lab-peak-$l.err
  log "lab peak $l end"
done
for r in 0 1; do
  for v in lift main; do
    [ $v = main ] && [ $r = 1 ] && continue
    for call in "pagerank weight=false precision=low" "components" "pagerank"; do
      tag=$(echo $call | tr ' =' '_-')
      log "product $v path29 $tag r$r begin"
      scope 40G $E/../venv-$v/bin/python -I $E/call.py $E/data/path29.eg $call 32GB \
        > $OUT/prod-$v-path29-$tag-r$r.jsonl 2> $OUT/prod-$v-path29-$tag-r$r.err
      log "product $v path29 $tag r$r end"
    done
    log "product $v ring84 r$r begin"
    scope 16G $E/../venv-$v/bin/python -I $E/call.py $E/data/ring84.eg pagerank 12GB \
      > $OUT/prod-$v-ring84-pagerank-r$r.jsonl 2> $OUT/prod-$v-ring84-pagerank-r$r.err
    log "product $v ring84 r$r end"
  done
done
log done
