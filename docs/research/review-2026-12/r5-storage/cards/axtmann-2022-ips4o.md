---
id: axtmann-2022-ips4o
title: Engineering In-place (Shared-memory) Sorting Algorithms
authors: Michael Axtmann, Sascha Witt, Daniel Ferizovic, Peter Sanders
year: 2022
venue: ACM Transactions on Parallel Computing 9(1), pp. 1–62
doi: 10.1145/3505286
arxiv: 2009.13569
record: crossref:10.1145/3505286
fulltext: https://arxiv.org/abs/2009.13569 (v2, 3 Feb 2021; the text read)
local: /home/tux/graphlab/papers/ingest-query/2022-axtmann-ips4o.pdf sha256:f230f950f857c7d5a64fb17061db7407a7ebb202322f928da3972f0f7c5e6dd5
code: https://github.com/ips4o/ips4o and https://github.com/ips4o/ips2ra (BSD-2-Clause, licence from the GitHub API; not cloned). Rust crates read: rdst https://github.com/Nessex/rdst @ 2625fac53f749705845415ff30495eefcbda502b (MIT OR Apache-2.0), voracious_sort https://github.com/lakwet/voracious_sort @ ee64a6e9fdeb1837be40f4d3201431ae5d0b2030 (MIT), rayon-1.12.0 from the local cargo registry (MIT OR Apache-2.0)
read: full
read_parts: [§1–8, Algorithms 1–4, Tables 1–5 (Tables 1 and 4 checked on the rendered PDF pages 32 and 41), Figs. 11–17 (text only), App. A.2 with Table 6, App. B (first page), App. C Tables 7–15 (rows for uint32/uint64/Pair on A1x16), proofs of §5 skimmed]
retrieved: 2026-11-30
area: r5-storage
cites: []
cited_by: [dong-2024-dovetailsort, dong-2023-semisort]
---
**Problem and contract.** General in-memory sorting of an array, sequential and shared-memory
parallel. Output goes back to the input array. IPS4o is comparison-based (any type with `<`);
IPS2Ra is an MSD radix sort for unsigned integer keys built on the same partitioning
framework (§6). Both are **unstable** (§7 list; Dong et al. 2023, Table 2, also mark them not
deterministic). "In-place" means O(k·b) extra words per thread, independent of n
(Theorem 5.1); with an explicit task stack it is O(t·k·log_k(n/n0)) (Theorem 5.2). With
k = 256 buckets and b ≈ 2 KiB blocks (§6) this is a few hundred KiB per thread.

**How it works.** Each partitioning step has four phases (§4.1, Fig. 2). Sampling picks
k−1 splitters and builds a branchless decision tree, with equality buckets when splitters
repeat (§4.1.1, Algorithm 1). Classification: each thread scans its stripe and fills k local
buffer blocks; a full buffer is flushed back into the already-read front of its own stripe
(§4.1.2, Fig. 3). Block permutation: per-bucket atomic read/write pointers (one 128-bit word,
CAS) move whole blocks to their bucket (§4.1.3, Figs. 5–7). Cleanup fixes partial blocks at
bucket edges (§4.1.4). Large subproblems run with thread groups sized to the subproblem;
small ones go to per-thread stacks, with voluntary work sharing (§4.2, Algorithm 2). IPS2Ra
replaces the tree by a digit extractor and uses SkaSort below 2^12 elements (§6). Base
case: insertion sort, n0 = 16 (§6). Sorted input is detected and returned early (§6).

**Results, with their conditions.**
- Setup (§7): gcc 7.5 `-march=native -O3`; machines A1x16 (Ryzen 9 3950X, 16 cores, 32 GiB),
  A1x64 (EPYC 7702P), I2x16 (2× E5-2683 v4), I4x20 (4× Gold 6138). Arrays generated in RAM,
  warm; average of all runs but the first; sequential sizes ≥ 2^18 B and parallel ≥ 2^21·t B
  enter the averages; Sorted, ReverseSorted and Zero are excluded from aggregates (§7.1).
  Sort only; no I/O, no dedup. Hyper-threading on (§7, §7.5.3).
- **Sequential, Table 1 (all machines, average slowdown, geometric mean):** totals for
  I1S2Ra / BlockPDQ / std::sort are uint64 1.07 / 1.54 / 2.95, uint32 1.16 / 1.93 / 3.93,
  Pair (8 B key + 8 B value) 1.10 / 1.97 / 2.45. As ratios: BlockPDQ is 1.4–1.8× and
  std::sort 2.2–3.4× slower than I1S2Ra. **This corrects** `sota-io-memory.md` C6 (copied into
  m2-08), which says "BlockPDQ 1.5–2.7×, std::sort 2.4–3.4×": 2.7× occurs only in single rows
  (e.g. Pair TwoDup 2.81 vs 1.01), not in the totals. Ratios of average slowdowns only
  approximate pairwise ratios. BlockPDQ wins on AlmostSorted (1.04–1.72× faster, §7.2.1).
- **Parallel, A1x16 (Table 14, our class of machine):** IPS4o / IPS2Ra totals: uint32 1.09 /
  1.07, uint64 1.03 / 1.17, Pair 1.02 / 1.19. On a 16-core desktop in parallel, the radix
  sort ties on u32 and loses on wider records. Across machines (Table 4) IPS2Ra beats IPS4o
  on uint32 by 1.37× on average (§7.5.1).
- **Scaling (Fig. 14, §7.5.3):** speedup of IPS4o over the *sequential I1S4o*, 2^30 uint64
  Uniform, interleaved array: 8.37 on A1x16 (32 threads on 16 cores), 40.92 on A1x64,
  17.49 on I2x16, 20.91 on I4x20. IPS2Ra's speedup is higher than IPS4o's at few cores and
  levels out at many cores. In parallel the permutation phase costs 11.59× (IPS4o) and 19.88×
  (IPS2Ra) more work than sequentially, "mainly caused by memory bottlenecks" (§7.6, Fig. 17).
- Small inputs: below n = 2^26 classification and setup dominate; excluding the sorter
  object's construction makes IPS4o 3.74× faster at n = 2^24 (§7.6).
- I/O volume (App. A.2, Table 6): one level of I1S4o moves 32n B (r+w twice) plus 16n once;
  non-in-place S4o 35n per level plus 49n once, from write-allocates, oracle and page zeroing
  ("done by a single thread" in Linux, footnote 8).
- NUMA (Tables 2–3): on one socket the array layout does not matter (≤ 1.03).

**Limits.** Authors: AlmostSorted inputs, small (cache-sized) inputs, and the x86-only
128-bit CAS (portable variant uses locks, slower with few distinct keys, §8). IPS2Ra is a
prototype with less careful choice of k (§7.6, §8). Ours: all data are synthetic
distributions of 2^i elements; no graph data. The speedup is self-relative to a comparison
sort, so a faster sequential code shows less speedup at the same bandwidth. Unstable and,
with payloads, not deterministic across runs or thread counts. No pure-Rust port: crate
`ips4o` 0.0.0 (2020) is an empty name reservation (crates.io API); `ips2ra` does not exist.

**Takeaways for Everygraph.**
- m2-08 / m3-22 scaling box: the "realistic ceiling about 8×" is IPS4o's self-speedup for
  2^30 u64 keys (8 GiB) on a 3950X with dual-channel DDR4. It is not a ceiling for a bucket
  sort of a small graph. The useful bound is bytes moved per phase ÷ measured bandwidth,
  which the planned per-phase GB/s profile gives. For lj-sized inputs, per-call setup
  matters (§7.6); reuse buffers across buckets.
- m2-08 radix box (C6): the sequential gain (1.4–1.8× over BlockPDQ on u32/u64/16 B) is the
  number that transfers, because each thread sorts its own bucket. If the bucket does not fit
  in cache, the parallel A1x16 numbers (radix ≈ samplesort) are the better predictor. Note:
  Rust's `sort_unstable` is no longer pdqsort; it is ipnsort (local core source,
  `library/core/src/slice/sort/unstable/mod.rs:15`, nightly 2026-11-24). rayon's
  `par_sort_unstable` is still parallel pdqsort with a sequential partition per level
  (`rayon-1.12.0/src/slice/sort.rs:8, 930–933, 829ff`): its top-level partition is serial.
- Determinism (D14): with a total key (packed `local_src|target`, plus time and input
  position for events, as m2-08 already says), any correct sort gives the same bytes, so an
  unstable parallel sort is safe. With a non-total key and payload columns it is not.
- Memory budget: the in-place property matters only if we sort a whole wave at once. The
  bucketed design already bounds extra memory to one bucket buffer per thread.
- Pure Rust options (crates.io API, 2026-11-30): `rdst` 0.20.14 (released 2024-02-02,
  MIT/Apache, 11 `unsafe` sites in `src/`, stable and unstable, LSB/MSD/Ska/regions tuners,
  a "mostly in-place" low-memory tuner, rayon optional); `voracious_radix_sort` 2.1.2
  (released 2026-11-28, MIT, ~550 `unsafe` occurrences, v2 rewrite days old, README tells to
  plan for a buffer as large as the array; its multithread sort is unchanged 1.x code derived
  from RegionsSort); rayon `par_sort` (stable merge sort, allocates a buffer of `len`,
  `sort.rs:1509, 1541`). wasm32 was not checked for any of them.
- Cheapest test: on Friendster buckets in RAM, time per-list `sort_unstable_by_key`
  (`crates/everygraph-ingest/src/build/finish.rs:137`) against one LSD radix of the packed
  key per bucket, 1 and 16 threads, hashes equal.

**Safe claims and do-not-claim.** Safe: "IPS4o is in-place with O(kb) extra per thread
(Thm 5.1)"; "sequentially I1S2Ra beats BlockPDQ by about 1.4–1.8× on u32/u64/16-byte pairs
(Table 1 totals)"; "IPS4o reaches 8.37× over its sequential version with 32 threads on a
16-core 3950X for 2^30 u64 keys (Fig. 14)". Do not claim: "sorting cannot scale beyond 8× on
16 cores"; "radix sort is faster than samplesort in parallel" (A1x16 Table 14 says it ties or
loses); "BlockPDQ is Rust's sort_unstable"; "IPS4o is deterministic".

**Citation leads.** RegionsSort (Obeya et al., SPAA 2019) and its Rust derivative in
voracious; RADULS2 (Kokot et al. 2017, already in papers/ingest-query); Polychroniou & Ross
SIGMOD 2014 (partitioning, non-temporal writes); ipnsort/driftsort write-ups (Bergdoll &
Peters, sort-research-rs) for Rust's current std sorts; Bingmann et al. 2020 small-set sorters.

**Decision proposed.** monitor. Keep the bucketed counting design; run the C6 radix A/B as
planned, judged on sequential per-bucket time. Do not port IPS4o (no Rust port, large
code, x86 128-bit CAS, unstable). Correct the C6 numbers and the "8× ceiling" wording.
