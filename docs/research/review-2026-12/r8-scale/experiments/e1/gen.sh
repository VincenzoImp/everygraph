#!/bin/bash
# Text edge lists for r8 E1. Path of 2^29 nodes with the pair 0-1 written twice (a
# multigraph, so that weight=True is weighted); the C2 ring lattice of audit D-01.
set -eu
D=/home/tux/graphlab/scratch/exp-fsb/e2/data
mkdir -p $D
N=$((1<<29))
mawk -v n=$N 'BEGIN { print "source\ttarget"; for (i = 0; i < n - 1; i++) printf "%d\t%d\n", i, i + 1; print "0\t1" }' > $D/path29.tsv
mawk -v n=8400000 'BEGIN { print "source\ttarget"; for (i = 0; i < n; i++) for (k = 1; k <= 8; k++) printf "%d\t%d\n", i, (i + k) % n; print "0\t1" }' > $D/ring84.tsv
ls -la $D
