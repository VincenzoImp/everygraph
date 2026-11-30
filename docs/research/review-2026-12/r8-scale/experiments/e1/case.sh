#!/bin/bash
# Runs "$@" inside the current scope; then prints the scope's memory.peak.
cg=/sys/fs/cgroup$(cut -d: -f3 /proc/self/cgroup)
"$@"
rc=$?
echo "{\"scope_memory_peak\": $(cat $cg/memory.peak), \"exit\": $rc}"
