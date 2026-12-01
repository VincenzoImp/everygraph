#!/usr/bin/env python3
"""Hashes at 1 and 4 threads, seed 1, one iteration (16 threads come from the quality plan)."""
D = "/home/tux/graphlab/data/csr"
for g, lim in [("web-google", "8G"), ("roadnet-ca", "8G"), ("lj", "8G"), ("orkut", "8G"), ("twitter-sym", "32G")]:
    for t in (1, 4):
        for arm in ["today", "b", "d", "dbest"]:
            print(f"h-{g}-t{t}-{arm}\t{lim}\t{arm}\t--graph {D}/{g} --threads {t} --seed 1 --iterations 1")
