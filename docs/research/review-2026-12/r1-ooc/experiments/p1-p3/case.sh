#!/bin/bash
# One case inside its scope: evict the data part (as bench/specs/semi-external.toml does),
# optionally read it once into the page cache (P3), snapshot the cgroup, run the
# benchmark as a child (so its /proc io adds up into this shell's), snapshot again.
# Usage: case.sh PREFIX DATA WARM BENCH ARGS...
set -u
pre=$1; data=$2; warm=$3; shift 3
cg=/sys/fs/cgroup$(cut -d: -f3 /proc/self/cgroup)
python3 -I -c 'import os,sys; fd=os.open(sys.argv[1], os.O_RDONLY); os.posix_fadvise(fd, 0, 0, os.POSIX_FADV_DONTNEED)' "$data"
[ "$warm" = 1 ] && cat "$data" > /dev/null
snap() {
  {
    echo "time $(date +%s.%N)"
    echo "loadavg $(cat /proc/loadavg)"
    echo "cgroup $cg"
    echo "memory.max $(cat $cg/memory.max) memory.swap.max $(cat $cg/memory.swap.max)"
    echo "memory.current $(cat $cg/memory.current) memory.peak $(cat $cg/memory.peak)"
    echo "## proc_self_io"; cat /proc/$$/io
    echo "## cpu.stat"; cat $cg/cpu.stat
    echo "## memory.pressure"; cat $cg/memory.pressure
    echo "## memory.events"; cat $cg/memory.events
    echo "## memory.stat"; cat $cg/memory.stat
    echo "## host io.stat (root cgroup, whole device)"; cat /sys/fs/cgroup/io.stat
    echo "## host diskstats"; grep ' nvme0n1 ' /proc/diskstats
  } > "$1"
}
snap "$pre.before.txt"
"$@"
rc=$?
snap "$pre.after.txt"
exit $rc
