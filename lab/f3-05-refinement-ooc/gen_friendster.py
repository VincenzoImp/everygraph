#!/usr/bin/env python3
"""Friendster level 0 at 8 GiB through the block cache (as FINDINGS § F3-02): 2.5 GiB of
frames, direct reads, K = 64, 16 threads, seed 0; two rounds, arms rotated."""
S = "/home/tux/graphlab/scratch/f3-05-refinement-out-of-core/stores/friendster"
arms = ["today", "b", "d", "dbest", "louvain"]
for rnd in (1, 2):
    for i in range(len(arms)):
        arm = arms[(i + rnd) % len(arms)]
        refine = " --refine louvain" if arm == "louvain" else ""
        env = "today" if arm == "louvain" else arm
        print(f"f-r{rnd}-{arm}\t8G\t{env}\t--graph /home/tux/graphlab/data/csr/friendster --store {S} --source cached --threads 16 --levels 1 --direct 1 --cache-mib 2560 --read-ahead 64{refine}")
