#!/bin/bash
# r7 E4b / r11: Friendster PageRank f32 (10 iterations, no tolerance) and WCC, the
# planner choosing the regime, at budgets around the in-memory switch. 2 rounds, the
# budget order ascending then descending. Each call starts with the file evicted from
# the page cache, under MemoryMax = budget + 1 GiB.
set -u
E=/home/tux/graphlab/scratch/exp-fsb
OUT=$E/e3/raw
FILE=$E/e3/data/friendster.eg
load() { cut -d' ' -f1-3 /proc/loadavg; }
log() { echo "$(date -u +%FT%TZ) $* load $(load)" >> $OUT/rounds.log; }
BUDGETS="${BUDGETS:-8 10 11 11.5 12 12.5 13 14 16}"
log start
for r in 0 1; do
  if [ $r = 0 ]; then list=$BUDGETS; else list=$(echo $BUDGETS | tr ' ' '\n' | tac | tr '\n' ' '); fi
  for b in $list; do
    lim=$(python3 -c "print(int(($b + 1) * 1024))")M
    for k in pr wcc; do
      if [ $k = pr ]; then call="pagerank weight=false precision=low max_iter=10 tol=0"; else call="components"; fi
      log "r$r $b GiB $k begin"
      EVICT=1 systemd-run --user --scope -q -p MemoryMax=$lim -p MemorySwapMax=0 --setenv=EVICT=1 \
        $E/e2/case.sh $E/venv-main/bin/python -I $E/e2/call.py $FILE $call ${b}GiB \
        > $OUT/$k-$b-r$r.jsonl 2> $OUT/$k-$b-r$r.err
      log "r$r $b GiB $k end"
    done
  done
done
log done${TAG:-}
