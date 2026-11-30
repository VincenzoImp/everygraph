#!/bin/bash
# P1 and P3 of r1-ooc/synthesis.md § 1.4, exploratory: interleaved rounds of six cases.
# Usage: run.sh BENCH OUTDIR ROUNDS
# Each case runs in its own scope (`systemd-run --user --scope`, MemoryMax, no swap); the
# scope's shell (case.sh) snapshots the cgroup before and after the benchmark.
set -u
bench=$1; out=$2; rounds=${3:-3}
here=$(cd "$(dirname "$0")" && pwd)
data=/home/tux/graphlab/data/csr/friendster
store=/home/tux/projects/everygraph/bench/work/stores/friendster
common="run --graph $data --store $store --kernel pr32 --iters 10 --threads 16 --reps 1"
mkdir -p "$out"
declare -A limit=([ram]=20G [buf2g]=2G [dir2g]=2G [dir4g]=4G [dir8g]=8G [warm20g]=20G)
declare -A args=(
  [ram]="--source compressed"
  [buf2g]="--source streamed"
  [dir2g]="--source streamed --direct 1"
  [dir4g]="--source streamed --direct 1"
  [dir8g]="--source streamed --direct 1"
  [warm20g]="--source streamed"
)
order=(ram buf2g dir2g dir4g dir8g warm20g)
for r in $(seq 1 "$rounds"); do
  shift_by=$(( (r - 1) * 2 % ${#order[@]} ))
  echo "round $r start $(date -u +%FT%TZ) load $(cut -d' ' -f1-3 /proc/loadavg)" >> "$out/rounds.log"
  for i in $(seq 0 $(( ${#order[@]} - 1 ))); do
    c=${order[$(( (i + shift_by) % ${#order[@]} ))]}
    warm=0; [ "$c" = warm20g ] && warm=1
    tag="r${r}-p$((i + 1))-$c"
    systemd-run --user --scope --quiet --collect -p MemoryMax=${limit[$c]} -p MemorySwapMax=0 \
      -- bash "$here/case.sh" "$out/$tag" "$store/adjacency.data" "$warm" \
      "$bench" $common ${args[$c]} > "$out/$tag.json" 2> "$out/$tag.err"
    echo "  $tag exit $? $(date -u +%FT%TZ)" >> "$out/rounds.log"
  done
  echo "round $r end $(date -u +%FT%TZ) load $(cut -d' ' -f1-3 /proc/loadavg)" >> "$out/rounds.log"
done
echo done >> "$out/rounds.log"
