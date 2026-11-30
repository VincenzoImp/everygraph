#!/bin/bash
# Stops a streamed kcore or BFS run of question 3 after 120 s: these read the data part
# many times (round 1: europe-osm BFS 708 parts in 121 s). Finds each PID by its exact
# command (our binary, `--source streamed --direct 1`, kernel kcore or bfs-parents), logs
# the PID, its age and its read_bytes, and stops it.
while ! grep -q "^done" /home/tux/graphlab/scratch/g1/q3/raw/rounds.log; do
  for p in $(ps -eo pid=,args= | awk '$2=="/home/tux/graphlab/scratch/g1/bin/edge_map_bench" && /--source streamed --direct 1/ && (/--kernel kcore/ || /--kernel bfs-parents/) {print $1}'); do
    et=$(ps -o etimes= -p $p | tr -d ' ')
    if [ -n "$et" ] && [ "$et" -ge 120 ]; then
      rb=$(grep read_bytes /proc/$p/io)
      args=$(ps -o args= -p $p | grep -o -- '--store [^ ]*\|--kernel [^ ]*' | tr '\n' ' ')
      kill $p && echo "$(date -u +%FT%TZ) killed $p after ${et}s, $args $rb" >> /home/tux/graphlab/scratch/g1/q3/notes.txt
    fi
  done
  sleep 2
done
