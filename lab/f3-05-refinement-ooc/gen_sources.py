#!/usr/bin/env python3
"""Full runs (every level) through the block cache, seed 1, one iteration: the hash must
equal the raw CSR's of plan_hash and plan_quality."""
import os
S = "/home/tux/graphlab/scratch/f3-05-refinement-out-of-core/stores"
D = "/home/tux/graphlab/data/csr"
for g in ["web-google", "roadnet-ca", "lj", "orkut"]:
    mib = max(4, os.path.getsize(f"{S}/{g}/adjacency.data") // 4 >> 20)
    for arm, t in [("today", 16), ("b", 16), ("b", 4), ("d", 16), ("dbest", 16)]:
        print(f"s-{g}-t{t}-{arm}\t16G\t{arm}\t--graph {D}/{g} --store {S}/{g} --source cached --threads {t} --seed 1 --direct 1 --cache-mib {mib} --read-ahead 64")
