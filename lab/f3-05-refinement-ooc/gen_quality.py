#!/usr/bin/env python3
"""The interleaved quality plan: each seed is one round, arms rotated per seed."""
import sys
D = "/home/tux/graphlab/data/csr"
arms = ["today", "b", "d", "dbest"]
cases = [(g, it, "8G") for g in ["web-google", "roadnet-ca", "lj", "orkut"] for it in (1, 3)]
for seed in range(1, 8):
    for g, it, lim in cases:
        for i in range(len(arms)):
            arm = arms[(i + seed) % len(arms)]
            print(f"q-{g}-i{it}-s{seed}-{arm}\t{lim}\t{arm}\t--graph {D}/{g} --threads 16 --seed {seed} --iterations {it} --check 1")
    if seed <= 3:
        for i in range(len(arms)):
            arm = arms[(i + seed) % len(arms)]
            print(f"q-twitter-sym-i1-s{seed}-{arm}\t32G\t{arm}\t--graph {D}/twitter-sym --threads 16 --seed {seed} --iterations 1 --check 1")
