#!/bin/bash
# Interleaved rounds of the cases in CASES, the order rotated each round.
# Usage: run.sh OUTDIR ROUNDS CASES
# A line of CASES: TAG LIMIT WARM DATA COMMAND...  (DATA: the file evicted before the run,
# and read once into the page cache inside the scope when WARM is 1). Each case runs in
# its own scope (`systemd-run --user --scope`, MemoryMax, no swap); case.sh snapshots the
# cgroup before and after the command.
set -u
out=$1; rounds=$2; cases=$3
here=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$out"
mapfile -t lines < <(grep -v '^#' "$cases" | grep -v '^$')
n=${#lines[@]}
step=$(( n / rounds > 0 ? n / rounds : 1 ))
for r in $(seq 1 "$rounds"); do
  shift_by=$(( (r - 1) * step % n ))
  echo "round $r start $(date -u +%FT%TZ) load $(cut -d' ' -f1-3 /proc/loadavg)" >> "$out/rounds.log"
  for i in $(seq 0 $(( n - 1 ))); do
    read -r c limit warm data cmd <<< "${lines[$(( (i + shift_by) % n ))]}"
    tag="r${r}-p$((i + 1))-$c"
    systemd-run --user --scope --quiet --collect -p MemoryMax="$limit" -p MemorySwapMax=0 \
      -- bash "$here/case.sh" "$out/$tag" "$data" "$warm" $cmd > "$out/$tag.json" 2> "$out/$tag.err"
    echo "  $tag exit $? $(date -u +%FT%TZ)" >> "$out/rounds.log"
  done
  echo "round $r end $(date -u +%FT%TZ) load $(cut -d' ' -f1-3 /proc/loadavg)" >> "$out/rounds.log"
done
echo done >> "$out/rounds.log"
