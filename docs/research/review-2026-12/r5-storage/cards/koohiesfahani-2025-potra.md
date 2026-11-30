---
id: koohiesfahani-2025-potra
title: On Optimizing Locality of Graph Transposition on Modern Architectures (PoTra)
authors: Mohsen Koohi Esfahani, Hans Vandierendonck
year: 2025
venue: arXiv preprint
arxiv: 2501.06872
record: openalex:W6948437865; arxiv:2501.06872 (no published version found)
fulltext: https://arxiv.org/abs/2501.06872
local: /home/tux/graphlab/papers/storage/2025-esfahani-transposition.pdf sha256:1d020623f1ee1d910cf987cce8fed82481195ab45a1669a579732a02959f9fc3
code: https://github.com/DIPSA-QUB/LaganLighter (C, OpenMP; not cloned; licence not checked)
read: full
read_parts: [§I–VII, Algorithms 1–2, Eqs. 1–3, Tables I–IV, Figs. 2–14 (values only where in text)]
retrieved: 2026-11-30
area: r5-storage
cites: [koohiesfahani-2024-paragrapher]
cited_by: []
---
**Problem and contract.** Shared-memory CSR → CSC transposition in RAM. Output lists are
**unsorted and in thread-dependent order** unless a sort follows; the sort is excluded from
all timings except §V-B (§V-A: "we do not include the sort time"). Extra memory near cache
size, unlike ScanTrans/MergeTrans, whose per-thread O(|V|) arrays use 6–26× the graph
size (Fig. 2) and run out of memory from clueweb09 up.

**How it works.** Atomic GT (Alg. 1): count in-degrees with `fetch_add`, prefix sum, then
scatter with `fetch_add` on insertion points. PoTra (Alg. 2): sample 1% of |V| positions
of the edges array, take the most frequent targets as high-degree vertices (HDV), number
of HDV k = |cache| / (|r|/α + d·t) (Eq. 1); a hash table maps HDV to a dense index; HDV get
per-thread 1-byte low counters + high-byte overflow counters and per-thread insertion
points, LDV use shared atomics. Each thread must process in step 3 the same partitions it
took in step 1 (`part2tid`), because HDV slots are private. A probe on a few edges picks
Atomic or HLH at run time (Step 0). Model: Eq. 2–3; HLH wins only if a cache-hit write
plus a hash probe costs less than an atomic miss.

**Results, with their conditions.** Zen2: 2 × EPYC 7702, 128 c, 2 TB, 8 NUMA nodes; Zen3:
2 × 7713; SPR: 2 × 6438Y+ with SMT (Table I). gcc 9.2, OpenMP, data in RAM.
- Atomic GT baseline on Zen2, 128 threads, unsorted (Table III): **twitter-2010 (1.5 G
  edges) 2.7 s** in CSR natural order, 3.7 s randomised; CSC 5.8 / 3.3 s. Friendster
  (3.6 G) 11.1 / 13.8 s.
- PoTra vs Atomic: 0.9–6.2× on Zen2, 0.9–8.7× on Zen3, mean 1.6× / 1.7× (§V-C, Figs. 8–9);
  on small graphs (|V| < 200 M, includes twitter and Friendster) at most 1.3× (Fig. 7);
  1.4–3.5× on randomised orders. On Sapphire Rapids HLH averages 0.9 ± 0.3× (§V-D): fast
  atomics there (540 ps miss vs 260 ps hit write) leave no room for the hash probe.
- Atomics cost < 10% over plain writes on SPR, Zen2, Zen3; 2.7× on SkyLakeX (Fig. 3).
- Scaling 16 → 128 cores: 3.2–4× (Fig. 11, g500 and msa10, not twitter). Step 3 dominates
  (Fig. 12). Neighbour sort with serial quicksort per list: up to ~60 s on the largest
  graphs, longer for random orders (Fig. 13). Sampling 0.4–1.6 s (Table IV).

**Limits.** Authors: load imbalance in step 3 (3.8 ± 4.4%), unimplemented fix; hash probe
cost machine-dependent. Ours: output order depends on scheduling (atomics, dynamic
partitions), so the bytes are not deterministic without a sort; no desktop CPU, no
two-channel memory system; the 16-core numbers are relative only.

**Takeaways for Everygraph.**
1. Our transpose (`crates/everygraph-ingest/src/build/transpose.rs`: stable counting sort
   into target buckets, each list sorted) is already deterministic. PoTra's gain is in
   unsorted scatter on random orders; with a stable bucket scatter, the order comes for
   free and no final sort runs. Do not adopt atomic scatter: it would need the sort that
   PoTra does not time.
2. Scale check for ADR 0006's target (≤ 15 s twitter-2010 at 16 threads): an unsorted
   atomic transpose takes 2.7 s on 128 Zen2 cores with 16 memory channels; at 16 cores
   and 3.2–4× less scaling, ~9–11 s on Zen2 (agent's arithmetic). The lab's 12.3 s at 32
   threads, sorted and deterministic, is in the same class. 15 s is reachable; a large
   win from PoTra itself is not expected on twitter (≤ 1.3×, Fig. 7).
3. Cheap idea that transfers: 1-byte counters with overflow for the degree count of the
   in-adjacency pass, which keeps the count array in L2/L3 (84% of vertices have degree
   < 256, Fig. 4). Deterministic; pure Rust; wasm-safe.
4. Falsifiable test (#240): a micro-benchmark on the 7950X of random `fetch_add` vs plain
   write miss rate (their LaganLighter `random-mem-bench` recipe), then the twitter
   transpose at 16 threads, phase times, sorted output, idle machine.

**Safe claims and do-not-claim.** Citable, with conditions (2 × EPYC 7702, 128
threads, data in RAM, unsorted output): atomic transposition of twitter-2010 takes 2.7 s
from the natural-order CSR (Table III); PoTra averages 1.6× over atomics on Zen2 and is at
most 1.3× on graphs with |V| < 200 M (Fig. 7); on Sapphire Rapids it averages 0.9×.
Do not claim: sorted or deterministic output from PoTra, timings that include the sort
(excluded except §V-B), or 16-core rates (our arithmetic only).

**Citation leads.** Wang et al., "Parallel Transposition of Sparse
Data Structures", ICS 2016 (10.1145/2925426.2926291), the ScanTrans/MergeTrans baselines.
Same group: "Exploiting in-Hub Temporal Locality in SpMV-based Graph Processing", ICPP 2021
(10.1145/3472456.3472462); LOTUS, PPoPP 2022 (10.1145/3503221.3508402). LaganLighter
random-memory benchmark (queue).

**Decision proposed.** experiment — only the byte-counter trick and the atomics probe;
reject atomic unsorted scatter for the product (determinism).
