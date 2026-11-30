---
id: dong-2023-semisort
title: High-Performance and Flexible Parallel Algorithms for Semisort and Related Problems
authors: Xiaojun Dong, Yunshu Wu, Zhongqi Wang, Laxman Dhulipala, Yan Gu, Yihan Sun
year: 2023
venue: SPAA 2023 (35th ACM Symposium on Parallelism in Algorithms and Architectures), pp. 341–353
doi: 10.1145/3558481.3591071
arxiv: 2304.10078
record: crossref:10.1145/3558481.3591071
fulltext: https://arxiv.org/abs/2304.10078 (v1, 20 Apr 2023; the text read)
local: /home/tux/graphlab/papers/ingest-query/2023-dong-semisort.pdf sha256:8ac17c5f22d76ff0a233d9fa942a2ab326fd176aa2e86210b87dca8b7d723e2f
code: https://github.com/ucrparlay/Parallel-Semisort (MIT, licence from the GitHub API; C++/ParlayLib; not cloned)
read: full
read_parts: [§1–6, Algorithm 1, Tables 1–5, Figs. 1–4, appendix figure captions (Figs. 7–27)]
retrieved: 2026-11-30
area: r5-storage
cites: [axtmann-2022-ips4o, gu-2015-semisort, dhulipala-2018-gbbs]
cited_by: [dong-2024-dovetailsort]
---
**Problem and contract.** Semisort: reorder records so that equal keys are contiguous;
groups in any order (§2.1). Also histogram and collect-reduce (§3.5). Needs a hash function
and `=` (semisort=) or `<` (semisort<). **Stable and race-free, so deterministic once the
seed is fixed** (§2.2, §4.1, Table 2). O(n) extra space (array T of size n, §3.4); "in-place"
means only that output overwrites the input.

**How it works.** (1) Sample n_L·log n keys; keys seen ≥ log n times get their own heavy
bucket (≤ 500), all others go to n_L = 2^10 light buckets by `h(k) mod n_L` (§3.1).
(2) Blocked distributing: split the input into ≤ 5000 subarrays; count per (subarray, bucket)
in a matrix C; column-major prefix sum gives each subarray's write offset in each bucket;
scatter (Alg. 1 lines 11–22, Fig. 2). Exact counts, so T has size n; C and X are sized to
fit the last-level cache (§3.6). (3) Recurse on light buckets; base case α = 2^14 by a
sequential chained hash table (=) or a stable comparison sort (<) (§3.3). A and T swap roles
across levels to avoid copy-backs (§3.4).

**Results, with their conditions.** 4× Xeon Gold 6252 (96 cores, 192 threads), clang 14 -O3,
`numactl -i all`; four runs, median of the last three (§5).
- n = 10^9, 64-bit keys and values, 15 distributions (Table 3): geometric mean semisort=
  0.807 s, semisort< 0.797, IPS4o 1.08, PLSS 1.44, PLIS 1.41, RegionsSort 1.46, IPS2Ra 1.53,
  GSSB 2.59.
- **Graph transpose** (Table 4), 32-bit vertex ids, input a CSR in RAM: Twitter (1.47 B)
  semisort-i= 0.714 s, semisort-i< 0.834, IPS4o 0.814, PLIS 0.900; LJ (69.0 M) 0.042 s vs
  PLIS 0.039; SD (2.04 B) 0.916 s. semisort-i uses the identity hash, so light buckets are
  `id mod 2^10`: **groups do not come out in vertex-id order**. The CSR offsets and any
  reordering of groups are not timed. So 0.714 s is not a sorted transpose.
- Self-speedup 50–80× for semisort= / semisort<, 30–50× for the integer versions (Fig. 3a,
  §5.1), on 192 threads.

**Limits.** Authors: O(n) extra space; the distribution step could borrow IPS4o's in-place
blocks (§6). Ours: group order depends on the hash and on which keys the sample marks heavy
(heavy ids follow light ids, §3.1), so the layout is reproducible with a fixed seed but not
canonical. A 4-socket machine only. No Rust port (crates.io: no `semisort` crate).

**Takeaways for Everygraph.**
- m2-28 `par::scatter` / m2-08 pass 2: the blocked-distributing step is the same design as
  our scatter table (blocks × buckets counts, prefix sum, stable writes). The paper supplies
  sizing evidence: keep the count matrix in LLC (2^10 buckets × ≤ 5000 subarrays, §3.6).
  Our table can reach 2048 buckets × many blocks × 8 B: check that it fits the 7950X's
  32 MiB L3 per CCD, or cap the block count. Cheapest test: vary the block count on orkut
  and time pass 2.
- Collect-reduce with a stable, deterministic order supports non-commutative reductions
  (§3.5, §4.1). That matches `duplicates="sum"` / `collapse` (first row in input order) only
  if the scatter is stable; ours is.
- Semisort is not the right primitive for the `.eg` adjacency: lists must be in node order
  with sorted neighbours. It fits group-by tasks where order is free (e.g. the ID
  dictionary's hashed path in m2-07/m2-25), but there the canonical-bytes rule (D14) again
  needs a fixed order.

**Safe claims and do-not-claim.** Safe: "a stable, race-free blocked distribution makes
parallel semisort deterministic and beats IPS4o by about 1.35× on 10^9 64-bit records on 96
cores (Table 3)". Do not claim: "Twitter transpose in 0.714 s" as a CSR build; any per-core
rate on a desktop.

**Citation leads.** Blelloch, Gibbons, Simhadri SPAA 2010 (low-depth cache-oblivious
samplesort, source of blocked distributing); Do, Graefe, Naughton TODS 2023 (sorting,
duplicate removal, grouping, aggregation); ParlayLib (SPAA 2020); Blelloch et al. PPoPP 2012
(internally deterministic parallel algorithms).

**Decision proposed.** monitor. It confirms the design of our deterministic scatter; adopt
nothing new beyond the cache-sizing check of the scatter table.
