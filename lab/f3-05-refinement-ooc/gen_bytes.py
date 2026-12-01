#!/usr/bin/env python3
"""Level 0 through the block cache with a cache of about a quarter of the store; arms
interleaved; `louvain` is refinement off. Seed 1 (the bench's default seed is 0)."""
import os
S = "/home/tux/graphlab/scratch/f3-05-refinement-out-of-core/stores"
D = "/home/tux/graphlab/data/csr"
for rnd in (1,):
    for g, lim in [("web-google", "8G"), ("roadnet-ca", "8G"), ("lj", "8G"), ("orkut", "8G"), ("twitter-sym", "16G")]:
        size = os.path.getsize(f"{S}/{g}/adjacency.data")
        mib = max(4, size // 4 >> 20)
        for arm in ["today", "b", "d", "dbest", "louvain"]:
            refine = "--refine louvain" if arm == "louvain" else ""
            env = "today" if arm == "louvain" else arm
            print(f"c-{g}-{arm}\t{lim}\t{env}\t--graph {D}/{g} --store {S}/{g} --source cached --threads 16 --seed 1 --levels 1 --direct 1 --cache-mib {mib} --read-ahead 64 {refine}")
