#!/bin/bash
# Rounds 2 and 3 of the sk-sym rerun: stop Icebug's Leiden on sk-sym at once (round 1
# ran it to its end or its 900 s limit; repeating it costs 30 min). Finds the PID by its
# exact arguments, logs it.
while ! grep -q "^done" /home/tux/graphlab/scratch/g1/p3/raw-b/rounds.log; do
  if grep -q "r1-sk-sym-leiden-t16-icebug" /home/tux/graphlab/scratch/g1/p3/raw-b/rounds.log; then
    for p in $(ps -eo pid=,args= | awk '$2=="/home/tux/graphlab/scratch/g1/venv-icebug/bin/python" && $5=="/home/tux/graphlab/data/sk-2005/csr/sk-sym" && $6=="leiden" {print $1}'); do
      kill $p && echo "$(date -u +%FT%TZ) stopped $p (Icebug Leiden on sk-sym, rounds 2-3)" >> /home/tux/graphlab/scratch/g1/p3/notes.txt
    done
  fi
  sleep 1
done
