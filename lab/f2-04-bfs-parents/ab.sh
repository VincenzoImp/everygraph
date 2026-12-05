#!/bin/bash
# f204-base: this crate built against 2bff9311 (main before #437); f204-new: built on the branch.
# ab.sh ROUNDS GRAPH... : f204 at main (base) and at the branch (new), and GAP, alternating; 16 threads
set -u
S=/home/tux/graphlab/scratch/f2-04; W=/home/tux/graphlab/scratch/m3-12-reference-runs/work/refs
lim="systemd-run --user --scope -q -p MemoryMax=8G -p MemorySwapMax=0"
rounds=$1; shift
for r in $(seq 1 $rounds); do
  for g in "$@"; do
    o=$S/ab-$g.jsonl; src=$W/sources/$g.txt; n=64; d=/home/tux/graphlab/data/export/$g
    [ $g = europe-osm ] && { src=$S/eosm2.txt; n=2; }
    echo "{\"round\": $r, \"load\": \"$(cut -d' ' -f1-3 /proc/loadavg)\"}" >> $o
    for b in base new; do
      $lim $S/f204-$b --graph $d --sources $src --threads 16 --rounds 1 | sed "s/}\$/, \"build\": \"$b\"}/" >> $o
    done
    if [ $n = 64 ]; then gargs="-n 64"; else gargs="-n 2 -r $(head -1 $src)"; fi
    t=$(OMP_NUM_THREADS=16 $lim $W/generic/gapbs/bfs -f $W/$g.sg $gargs | awk '/Average Time/ {print $3}')
    echo "{\"tool\": \"gap\", \"graph\": \"$g\", \"seconds\": $t}" >> $o
  done
done
echo done >> $S/ab-done
