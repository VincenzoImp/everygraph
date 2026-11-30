#!/bin/bash
# Runs the lines of PLAN in order: ROUND TAG LIMIT DATA COMMAND... (DATA: the file
# evicted before the run). Each run in its own scope (MemoryMax, no swap) through case.sh.
set -u
out=$1; plan=$2
here=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$out"
echo "start $(date -u +%FT%TZ) load $(cut -d' ' -f1-3 /proc/loadavg)" >> "$out/rounds.log"
while read -r r tag limit data cmd; do
  t="r${r}-$tag"
  systemd-run --user --scope --quiet --collect -p MemoryMax="$limit" -p MemorySwapMax=0 \
    -- bash "$here/case.sh" "$out/$t" "$data" 0 $cmd > "$out/$t.json" 2> "$out/$t.err" < /dev/null
  echo "  $t exit $? $(date -u +%FT%TZ) load $(cut -d' ' -f1 /proc/loadavg)" >> "$out/rounds.log"
done < "$plan"
echo "done $(date -u +%FT%TZ) load $(cut -d' ' -f1-3 /proc/loadavg)" >> "$out/rounds.log"
