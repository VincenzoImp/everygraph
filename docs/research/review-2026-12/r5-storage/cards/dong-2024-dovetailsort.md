---
id: dong-2024-dovetailsort
title: "Parallel Integer Sort: Theory and Practice"
authors: Xiaojun Dong, Laxman Dhulipala, Yan Gu, Yihan Sun
year: 2024
venue: PPoPP 2024 (29th ACM SIGPLAN Symposium on Principles and Practice of Parallel Programming), pp. 301–315
doi: 10.1145/3627535.3638483
arxiv: 2401.00710
record: crossref:10.1145/3627535.3638483
fulltext: https://arxiv.org/abs/2401.00710 (v1, 1 Jan 2024, with appendices A–C; the text read)
local: /home/tux/graphlab/papers/ingest-query/2024-dong-integersort.pdf sha256:f41fb5d25b5bf1288557eb218efe54972b4c428b368ea0ba06839f027bc1078d
code: https://github.com/ucrparlay/DovetailSort (MIT, licence from the GitHub API; C++/ParlayLib; not cloned)
read: full
read_parts: [§1–7, Algorithms 1–3, Tables 1–4, Figs. 1–4, App. A (determinacy), App. B (counting sort), App. C (scalability text; Figs. 5–36 by caption only)]
retrieved: 2026-11-30
area: r5-storage
cites: [axtmann-2022-ips4o, dong-2023-semisort, gu-2015-semisort]
cited_by: []
---
**Problem and contract.** Parallel **stable** integer sort of n records with keys in [r]
(§2.3). Output in the input array, but O(n) extra space (§2.3, Table 2: "In-place: No").
Deterministic once the random seed is fixed (App. A: race-free, internally deterministic).
The paper also proves O(n·sqrt(log r)) work for parallel MSD sorts (Thms 4.1, 4.4, 4.5).

**How it works.** MSD radix with digit γ ≈ sqrt(log r), in practice log2(n)/3 capped to
8–12 bits; base case θ = 2^14 by comparison sort (§6 "Parameter Selection"). Each level:
(1) sample, and give each heavy (frequent) key its own bucket placed right after the light
bucket of its MSD zone (§3.1, Alg. 2); (2) stable counting sort by bucket id (§3.2, App. B:
per-subarray count matrix, prefix sum, scatter); (3) recurse on light buckets only (§3.3);
(4) "dovetail merge" heavy buckets into the sorted light bucket of the same zone: copy the
smaller side out, place heavy buckets by binary search, use two reversals when source and
destination overlap (§3.4, Alg. 3, Fig. 3). Ping-pong between A and T to avoid copy-backs;
an overflow bucket replaces a max-key pass (§5).

**Results, with their conditions.** One machine: 4× Xeon Gold 6252, 96 cores / 192
hyper-threads, 1.5 TB, `numactl -i all`; six runs, median of the last five; in-memory
arrays, sort only (§6).
- Synthetic, n = 10^9, (32-bit key, 32-bit value) (Table 3): geometric mean DTSort 0.472 s,
  PLIS 0.601, RegionsSort 0.679, IPS4o 0.629, IPS2Ra 0.698. On 64-bit pairs: DTSort 0.882,
  IPS4o 1.07, PLIS 1.46.
- **Graph transpose** (Table 4): stable sort of the edges by target, (32, 32)-bit pairs, input
  already a CSR in RAM. LJ (69.0 M edges): DTSort 0.043 s, PLIS 0.043, RegionsSort 0.065,
  IPS4o 0.159, IPS2Ra segfault. Twitter (1.47 B): DTSort 0.888, IPS4o 0.891, PLIS 0.942,
  RS 1.05, IPS2Ra 3.24. ClueWeb (42.6 B): IPS4o 24.6 s fastest, DTSort 28.5. Not counted:
  reading, building the offsets, dedup, writing. The Twitter "0.714–0.888 s" range in
  `sota-ingest-query.md` § 2.3 mixes this paper (0.888, a sorted transpose) with the
  semisort paper's 0.714 s (a grouped, not id-ordered, output); see dong-2023-semisort.
- Heavy-key detection gains 25% (32-bit) and 1.50× (64-bit) on average over the same code
  without it (§6.3, Fig. 4a–b). DTMerge speeds the merge step up by up to 2.8× (§6.3).
- Scaling: "up to 72× on 192 hyper-threads" (App. C), self-relative. IPS2Ra and RADULS do
  not scale past 24 threads on the adversarial BExp inputs (§6.1, App. C).

**Limits.** Authors: worst case is keys right at the heavy threshold (Unif-10^3) and the
BExp distribution (§6.1). Ours: only a 4-socket 96-core machine, so the scaling says
nothing about a 16-core dual-channel desktop. O(n) extra space. Transpose input is a ready
CSR; the cost of the rest of a build is absent. C++ with ParlayLib; no Rust port found
(crates.io search "dovetail", 2026-11-30: no sort crate).

**Takeaways for Everygraph.**
- m2-08 in-adjacency (directed graphs): the paper states the method: "stably integer sort
  all edges using the key as the second vertex" (§6.2). If the out-CSR is sorted by source,
  a **stable** scatter by target yields in-lists already sorted by source, with no per-list
  sort. Our deterministic blocked scatter (m2-28 `par::scatter`, a count matrix with a
  column-major prefix sum) is stable by construction. Test: build in-adjacency both ways on
  lj and orkut, compare hashes and time.
- Dense u32 ids with n ≪ m are the counting-sort regime the paper sets aside (§1, §2.3: "the
  main use case for integer sort is when r = Ω(n)"). Our ≤ 2048 source-range buckets plus a
  per-bucket sort is a two-level MSD with a fixed first digit; the paper's parameters (8–12
  bits per level, base case 2^14) support keeping one level of ≤ 2^11 buckets.
- Heavy-key separation matters for duplicates. In our build, duplicate *pairs* are rare
  except with `duplicates="events"`; hub targets are frequent keys only in the transpose.
  It is not worth the dovetail machinery for our sizes.
- Memory: O(n) buffer, i.e. 2× the array; under our budget only per bucket, not globally.

**Safe claims and do-not-claim.** Safe: "DovetailSort transposes Twitter (1.47 B edges,
32-bit ids) in 0.888 s on 96 cores / 192 threads, sort only (Table 4)"; "stable and
deterministic with a fixed seed (App. A)". Do not claim: a per-core rate as if it held on a
16-core desktop; that it builds a CSR (offsets are not timed); that semisort and DTSort
times are the same task.

**Citation leads.** ParlayLib integer sort (PLIS, Blelloch et al. SPAA 2020); RegionsSort
(Obeya et al. SPAA 2019); Gu, Obeya, Shun APOCS 2021 (parallel in-place algorithms);
Wassenberg & Sanders Euro-Par 2011 (multi-core radix); citers of this paper not chased
(Crossref count 9).

**Decision proposed.** monitor. Adopt only the transferable rule (stable scatter gives
sorted transposed lists) as a test in m2-08 / m3-22; do not implement DovetailSort.
