#!/bin/bash
# r5 E1: three arms (raw CSR, EF index, flat index) in one process, order rotated by
# round; then perf counters of the source-level list op, one arm per process.
set -u
B=/home/tux/graphlab/scratch/exp-fsb/bin
D=/home/tux/graphlab/data/csr
OUT=/home/tux/graphlab/scratch/exp-fsb/e1/raw
load() { cut -d' ' -f1-3 /proc/loadavg; }
for g in orkut twitter-sym; do
  lim=8G; [ $g = twitter-sym ] && lim=28G
  for r in 0 1 2; do
    echo "$(date -u +%FT%TZ) $g round $r load_before $(load)" >> $OUT/rounds.log
    systemd-run --user --scope -q -p MemoryMax=$lim -p MemorySwapMax=0 \
      $B/pq_bench_flat --graph $D/$g --queries 20000 --rounds 2 --rotate $r --threads 16 \
      > $OUT/$g-r$r.jsonl 2> $OUT/$g-r$r.err
    echo "$(date -u +%FT%TZ) $g round $r exit $? load_after $(load)" >> $OUT/rounds.log
    # Control: the unpatched binary of main (raw and EF only), same process shape.
    systemd-run --user --scope -q -p MemoryMax=$lim -p MemorySwapMax=0 \
      $B/pq_bench_main --graph $D/$g --queries 20000 --rounds 1 --threads 16 \
      > $OUT/$g-main-r$r.jsonl 2> $OUT/$g-main-r$r.err
    echo "$(date -u +%FT%TZ) $g main round $r exit $? load_after $(load)" >> $OUT/rounds.log
  done
  for arm in raw ef flat; do
    d=$(mktemp -d /home/tux/graphlab/scratch/exp-fsb/perfXXXX)
    mkfifo $d/ctl $d/ack
    PQ_PERF_CTL=$d/ctl PQ_PERF_ACK=$d/ack systemd-run --user --scope -q -p MemoryMax=$lim -p MemorySwapMax=0 \
      --setenv=PQ_PERF_CTL=$d/ctl --setenv=PQ_PERF_ACK=$d/ack \
      perf stat -D -1 --control fifo:$d/ctl,$d/ack -x, -o $OUT/$g-perf-$arm.csv \
      -e cycles:u,instructions:u,cache-references:u,cache-misses:u,L1-dcache-load-misses:u \
      $B/pq_bench_flat --graph $D/$g --list-queries 2000000 --perf-only $arm \
      > $OUT/$g-perf-$arm.jsonl 2> $OUT/$g-perf-$arm.err
    echo "$(date -u +%FT%TZ) $g perf $arm exit $? load_after $(load)" >> $OUT/rounds.log
    rm -rf $d
  done
done
echo "$(date -u +%FT%TZ) done" >> $OUT/rounds.log
