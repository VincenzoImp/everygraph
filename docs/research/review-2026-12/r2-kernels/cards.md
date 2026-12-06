# r2-kernels: source cards

One section per source this area read. The heading is the card's id, which the syntheses
cite; the block under it is the card's record (title, authors, venue, identifiers, read
depth); the text after it is the note on the source.

## abdi-2023-rusty-pbbs

```yaml
title: Brief Announcement: Is the Problem-Based Benchmark Suite Fearless with Rust?
authors: Javad Abdi, Guowei Zhang, Mark C. Jeffrey
year: 2023
venue: SPAA 2023 (brief announcement)
doi: 10.1145/3558481.3591313
record: crossref:10.1145/3558481.3591313
local: /home/tux/graphlab/papers/kernels/2023-rusty-pbbs.pdf sha256:5f38088560a77fd13776fa2011784a919d45280a49460b340b6e6c2b4516c3b1
read: full
read_parts: [§1–4, Tables 1–2] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: [abdi-2024-fearless-rust]
```

**Problem and contract.** Not covered at this read depth.

**How it works.** Not covered at this read depth.

**Results, with their conditions.** A taxonomy; no performance numbers.

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** Not covered at this read depth.

**Safe claims and do-not-claim.** Not covered at this read depth.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** reject as a separate source (superseded by abdi-2024-fearless-rust).

## abdi-2024-fearless-rust

```yaml
title: When Is Parallelism Fearless and Zero-Cost with Rust?
authors: Javad Abdi, Gilead Posluns, Guozheng Zhang, Boxuan Wang, Mark C. Jeffrey
year: 2024
venue: SPAA 2024
doi: 10.1145/3626183.3659966
record: crossref:10.1145/3626183.3659966
fulltext: eecg.utoronto.ca/~mcj/papers/2024.rpb.spaa.pdf (author copy)
local: /home/tux/graphlab/papers/approx-rust/2024-abdi-fearless-rust.pdf sha256:260d73c785239943cc10a8739e4c94f9ca2aaf7c8aff9b939470d791641295a5
code: https://github.com/mcj-group/rpb @ 188c4f340449ebac2cf7c9f2a3ea7936657952f1 (MIT)
read: full
read_parts: [§1–8, Tables 1–3, Figs. 3–5, Listings 1–9; rpb/multiqueue/src/benchmarks/sssp/dijkstra.rs:57–117, enhanced_rayon/src/slice/mod.rs:48–68; appendices skimmed] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [abdi-2023-rusty-pbbs, rihani-2015-multiqueues]
cited_by: []
```

**Problem and contract.** Can PBBS-style parallel code be written in safe Rust at no cost? 14 benchmarks; a taxonomy of write patterns (read-only, stride, block, divide and conquer; single/range indirect with run-time checks; arbitrary writes needing atomics or locks).

**How it works.** Not covered at this read depth.

**Results, with their conditions.** c5.metal, 24 cores, one socket, rustc 1.69, Rayon 1.7 vs OpenCilk 2.0: geomean 1.09× faster at 1 thread, 1.44× slower at 24; every benchmark scales worse; uniqueness checks up to 2.8×; mutexes for large structs 4×; relaxed atomics almost free; 29% of shared accesses irregular.

**Limits.** One machine; Rayon runtime and code generation not separated.

**Takeaways for Everygraph.** Policy for our kernels: relaxed atomics (fetch_min on f64 bits for non-negative values), no SeqCst, unchecked indexing only in a small audited module (our branded indices), no Rayon join for tiny frontiers. Test: our SSSP relax loop with fetch_min(Relaxed) vs a SeqCst CAS loop on orkut at 16 threads. Relevant to the measured 1.09–1.10× of our generic PageRank over the lab kernel (engine.txt Q3).

**Safe claims and do-not-claim.** Safe: "a faithful Rust port of PBBS was 1.44× slower at 24 threads (SPAA'24)." Do not claim safe Rust is zero-cost for graph kernels.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** adopt as guidance (an ADR on memory ordering and unsafe modules).

## aberger-2016-emptyheaded

```yaml
title: EmptyHeaded: A Relational Engine for Graph Processing
authors: Christopher R. Aberger, Susan Tu, Kunle Olukotun, Christopher Ré
year: 2016
venue: SIGMOD 2016 (TODS 2017 extension)
doi: 10.1145/2882903.2915213
arxiv: 1503.02368
record: crossref:10.1145/2882903.2915213
local: /home/tux/graphlab/papers/r2-kernels/2015-aberger-emptyheaded.pdf sha256:7364953a89f0376ed2730c32687100adcabc78e9cedca2b89c92056569d22724
code: https://github.com/HazyResearch/EmptyHeaded (not cloned)
read: full
read_parts: [§1–6, App. A.1, Tables 1–10, Figs. 4–7; TODS not read] (delegated to a helper)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: []
```

**Problem and contract.** Not covered at this read depth.

**How it works.** Worst-case-optimal joins over generalized hypertree decompositions; 95% of time in set intersection; sets as sorted u32 or bitsets, chosen per set; SIMD galloping above a 32:1 size ratio, else SIMD shuffling.

**Results, with their conditions.** 48-core E5-4657L v2, load excluded (Table 5): orkut 2.36 s, LJ 0.48, Twitter 56.81; order changes time up to 3×. No GAP/GBBS comparison.

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** Only the intersection policy matters for #51 (galloping threshold, optional bitset). Test merge vs merge+galloping on orkut; drop galloping below 5%.

**Safe claims and do-not-claim.** Do not claim faster than GAP or GBBS (never compared).

**Citation leads.** Not covered at this read depth.

**Decision proposed.** experiment with the intersection policy; reject the engine.

## akiba-2013-pll

```yaml
title: Fast Exact Shortest-Path Distance Queries on Large Networks by Pruned Landmark Labeling
authors: Takuya Akiba, Yoichi Iwata, Yuichi Yoshida
year: 2013
venue: SIGMOD 2013
doi: 10.1145/2463676.2465315
arxiv: 1304.4661
record: crossref:10.1145/2463676.2465315
local: /home/tux/graphlab/papers/r2-kernels/2013-akiba-pll.pdf sha256:11aa6c43bec94cbcd41395fd3c69adc8caef8187d06b66e859f523f0d828bfe7
read: full
read_parts: [§1–8, Algs. 1–3, Theorems 4.1–4.4, Tables 1, 3, 4, Fig. 2] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: []
```

**Problem and contract.** Not covered at this read depth.

**How it works.** Pruned BFS from nodes in degree order; prune when labels already give the distance; u8 distances; t bit-parallel BFSs of 64 roots first; sequential, order-dependent build.

**Results, with their conditions.** Xeon X5670, one thread (Table 3): Hollywood (1.1 M, 114 M) 15,164 s, 12 GB, 15.6 µs/query, 2,098 + 64 labels per node; Indochina (7.4 M, 194 M) 6,068 s, 22 GB; BFS 1.2–1.5 s per query on the same graphs.

**Limits.** Labels grow on dense social graphs; the index far exceeds the graph; sequential build.

**Takeaways for Everygraph.** A whole-graph index on Friendster or twitter is infeasible within a budget (hundreds of GB by extrapolation); keep #96's scope (the k-core or a quotient). The bit-parallel landmark layer is cheap and exact. A fixed order gives a canonical index.

**Safe claims and do-not-claim.** Do not claim it scales to billions of edges.

**Citation leads.** PSL (parallel PLL, SIGMOD'19); hub labeling; ALT.

**Decision proposed.** experiment, restricted to the core or a quotient (#96).

## arasu-2002-pagerank

```yaml
title: PageRank Computation and the Structure of the Web: Experiments and Algorithms
authors: Arvind Arasu, Jasmine Novak, Andrew Tomkins, John Tomlin
year: 2002
venue: WWW 2002 poster
record: none found by API (poster)
fulltext: http://archives.iw3c2.org/www2002/CDROM/poster/173.pdf
local: /home/tux/graphlab/papers/r2-kernels/2002-arasu-pagerankstructure.pdf sha256:ef22fda6a8632106e82a2ecb1b239041c23fd5bfb7f8e53b520cc1cc3def60a4
read: abstract
read_parts: [poster, Fig. 2] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: []
```

**Problem and contract.** Not covered at this read depth.

**How it works.** Not covered at this read depth.

**Results, with their conditions.** Gauss–Seidel "clearly converges much faster" (Fig. 2 only, no numbers); proposes solving in bow-tie/SCC block order.

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** Not covered at this read depth.

**Safe claims and do-not-claim.** Not covered at this read depth.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** marginal; no decision.

## azad-2020-gapframeworks

```yaml
title: Evaluation of Graph Analytics Frameworks Using the GAP Benchmark Suite
authors: Ariful Azad, Mohsen Mahmoudi Aznaveh, Scott Beamer, et al. (27 authors)
year: 2020
venue: IISWC 2020
doi: 10.1109/IISWC50251.2020.00029
record: openalex:W3107316479
local: /home/tux/graphlab/papers/kernels/2020-azad-gap-frameworks.pdf sha256:1e6b7e132f7e38fae816111f110dbbfbb22fcc0d00487414e2751f7d82bb3249
read: full
read_parts: [§I–VI, Tables I–V] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [beamer-2015-gap, beamer-2012-dobfs]
cited_by: [wheatman-2024-byo]
```

**Problem and contract.** Same-hardware, developer-tuned comparison of GAP, SuiteSparse:GraphBLAS (LAGraph), Galois, GraphIt, GKC and NWGraph on the 30 GAP tests, under a Baseline and an Optimized rule set. GBBS and Ligra are absent.

**How it works.** Not covered at this read depth.

**Results, with their conditions.** 2 × Xeon Platinum 8153 (32 cores, 64 hyper-threads), 384 GB. No framework beat GAP's BFS on Web, Twitter, Kron or Urand (Baseline, Table V); on Road, Galois (asynchronous) reached 351% and GKC 158%. PageRank: Gauss–Seidel codes (Galois, NWGraph, GKC) beat Jacobi GAP, up to 3.3–3.7× on Road. SSSP: GAP best, mostly from bucket fusion. CC: Afforest wins except GKC on Urand. TC: GKC wins everywhere (SIMD, relabelling).

**Limits.** Developer-run with wide latitude in Optimized; verification ambiguous (a BC bug in GAP was found); one machine; Road timings unstable.

**Takeaways for Everygraph.** Use its Baseline rules for our competitor tables. Gauss–Seidel PageRank is the largest algorithmic win but order-dependent; our block count (counts/gs-count.md) says a deterministic block form keeps little of it on social graphs in input order.

**Safe claims and do-not-claim.** Safe: "On one 32-core machine, no framework beat GAP's BFS on the four low-diameter GAP graphs under the Baseline rules." Do not claim it compared GBBS or Ligra.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** adopt the Baseline rules as our benchmark protocol; monitor the rest.

## balaji-2020-cobra

```yaml
title: COBRA: hardware propagation blocking (arXiv 2011.08451)
authors: Vignesh Balaji, Brandon Lucia
year: 2020
venue: arXiv 2011.08451
arxiv: 2011.08451
record: arxiv:2011.08451
local: /home/tux/graphlab/papers/r2-kernels/2020-balaji-cobra.pdf sha256:30ac25adea7be73e505183527fca84b1d28e2b58d4c8f538e72c088018c9c137
read: abstract
read_parts: [abstract] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: []
```

**Problem and contract.** Not covered at this read depth.

**How it works.** Not covered at this read depth.

**Results, with their conditions.** Hardware propagation blocking, up to 4.6× end to end, simulated.

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** Confirms that binning traffic is the cost to cut; no lever.

**Safe claims and do-not-claim.** Not covered at this read depth.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** reject (hardware).

## balaji-2021-popt

```yaml
title: P-OPT: Practical Optimal Cache Replacement for Graph Analytics
authors: Vignesh Balaji, Neal Crago, Aamer Jaleel, Brandon Lucia
year: 2021
venue: HPCA 2021
doi: not verified (an earlier guess resolved to another work)
record: none yet
local: /home/tux/graphlab/papers/r2-kernels/2021-balaji-popt.pdf sha256:fed37436c9f692a52f1b11d550e55d492edd5fff8c3d07f0f885e57c292785e1
read: partial
read_parts: [abstract, method] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: []
```

**Problem and contract.** Not covered at this read depth.

**How it works.** Not covered at this read depth.

**Results, with their conditions.** Sniper simulator: 33% over LRU on average; building the re-reference matrix costs 19.8% of PageRank time.

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** Hardware replacement policy; no lever.

**Safe claims and do-not-claim.** Not covered at this read depth.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** reject (hardware).

## beamer-2012-dobfs

```yaml
title: Direction-Optimizing Breadth-First Search
authors: Scott Beamer, Krste Asanović, David A. Patterson
year: 2012
venue: SC 2012
doi: 10.1109/SC.2012.50
record: openalex:W4253426709
local: /home/tux/graphlab/papers/kernels/2012-beamer-dobfs.pdf sha256:46012bc4cd856757ab7598fbb38fa00a9c981b7b6662f0031eb968ed9dba4d50
code: see beamer-2015-gap (gapbs bfs.cc)
read: full
read_parts: [§I–VII, Tables I–IV, Figs. 1–16] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: [beamer-2015-gap, shun-2013-ligra, dong-2024-pasgal, wen-2025-practicalbfs, then-2014-msbfs]
```

**Problem and contract.** BFS with parents on low-diameter graphs; top-down wastes most edge checks in the middle levels.

**How it works.** Bottom-up step: each unvisited node scans its neighbours and stops at the first frontier member; only the child writes, no atomics. Switch top-down → bottom-up when m_f > m_u/α and growing; back when n_f < n/β and shrinking.

**Results, with their conditions.** 2 × E5-2680 (16 cores), 64 sources, allocation included: α = 14, β = 24 (Figs. 8–9); 2.4–7.8× over a top-down-with-check baseline, mean 3.9× (Fig. 10), within 10% of an oracle.

**Limits.** Low-diameter graphs only; machine-tuned constants; directed graphs need the transpose.

**Takeaways for Everygraph.** The bottom-up rule gives the smallest valid parent with ascending lists: determinism is free in bottom-up rounds. For semi-external sources a bottom-up round reads in-lists in node order, which streams (inference). Re-tune α/β on the 7950X.

**Safe claims and do-not-claim.** Safe: "Direction optimization gave 2.4–7.8× on a 16-core 2012 machine." Do not claim α/β optimal here.

**Citation leads.** Yasui et al. (NUMA DO-BFS); Ligra-DAT (TST'26, density-scaled threshold).

**Decision proposed.** adopt (in use); keep the bottom-up parent rule; experiment: re-tune α/β.

## beamer-2015-gap

```yaml
title: The GAP Benchmark Suite
authors: Scott Beamer, Krste Asanović, David Patterson
year: 2015 (v4 2017)
venue: arXiv
arxiv: 1508.03619
record: openalex:W1807272711
fulltext: https://arxiv.org/abs/1508.03619v4
local: /home/tux/graphlab/papers/kernels/2015-beamer-gap.pdf sha256:7a84108f196fcfc570432ea1fb4e35ae3f713bf06026c5a839f5a48d60228c16
code: https://github.com/sbeamer/gapbs @ 941462c7c42e786e4e006a9211b0576ef78d23f7 (BSD-style, UC Regents)
read: full
read_parts: [§1–3, App. A, Table 1; src/bfs.cc:46–260 (BUStep and TDStep re-checked by the area author), sssp.cc:65–140, cc.cc:25–140, benchmark.h:31–122, graph.h:98–145, sliding_queue.h] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [beamer-2012-dobfs]
cited_by: [azad-2020-gapframeworks, dhulipala-2018-gbbs, dong-2024-pasgal, wheatman-2024-byo]
```

**Problem and contract.** A specification of six kernels (BFS with parents, SSSP distances, PageRank to Σ|Δ| < 1e-4, CC, BC from 4 sources, TC) on five graphs, with reference code. Rules (§2.3): one layout for all kernels; conversions and relabelling timed; original labels in outputs; one implementation for all graphs; only SSSP's Δ per graph; 64 trials for BFS/SSSP, 16 for PR/CC/BC, 3 for TC.

**How it works.** BFS: direction-optimizing; the parent array starts at −out_degree so top-down counts scout edges without offset reads (bfs.cc:81, 118); bottom-up with bitmaps scans each unvisited node's in-list in order and stops at the first frontier neighbour (BUStep, bfs.cc:46–64); top-down sets parents by CAS (TDStep, bfs.cc:67–89); α = 15, β = 18. SSSP: Δ-stepping with thread-local bins and bucket fusion below 1000 entries. CC: Afforest (the text still says Shiloach–Vishkin). Verifiers per kernel.

**Results, with their conditions.** The specification paper has no timing tables. Our official orkut run: GAP BFS with parents 0.0156 s vs ours 0.0836 s; SSSP f64 0.185 vs 0.232; CC 0.0127 vs 0.0181; PageRank 0.456 vs 0.505 (R file).

**Limits.** Text older than the code; PR tolerance allows summation-order noise; no determinism requirement.

**Takeaways for Everygraph.** **GAP's bottom-up step already yields our deterministic parent** (the first frontier neighbour in a sorted list is the smallest parent at depth d−1); only top-down rounds race. So our 5.4× BFS gap is not the price of determinism. An issue-sized rewrite: −degree encoding in the parent array, bitmap frontier in bottom-up, thread-local queue buffers, and `fetch_min` on the parent in top-down (with a separate visited bit). Expected to close most of the gap with determinism kept (inference). GAP's rules are the right fairness rules for our official numbers; check that ours time the parent pass and allocation as GAP's trial time does. Memory: 8 B per node index, 4 B per neighbour (8 B weighted), out and in for directed graphs.

**Safe claims and do-not-claim.** Safe: the GAP rules as listed. Do not claim "GAP CC = Shiloach–Vishkin".

**Citation leads.** Azad IISWC'20; ordered GraphIt (bucket fusion); Afforest.

**Decision proposed.** adopt the GAP rules and the BFS techniques; experiment: deterministic-parent DO-BFS as above (P2).

## beamer-2015-locality

```yaml
title: "Locality Exists in Graph Processing: Workload Characterization on an Ivy Bridge Server"
authors: Scott Beamer, Krste Asanović, David Patterson
year: 2015
venue: IISWC 2015, pp. 56–65
doi: 10.1109/IISWC.2015.12
record: crossref:10.1109/iiswc.2015.12
fulltext: http://scottbeamer.net/pubs/beamer-iiswc2015.pdf
local: /home/tux/graphlab/papers/r2-kernels/2015-beamer-locality.pdf sha256:73bae3a345ae81f1ecb230fc336174b3943f04b0fe5e44f1ff4ba1865bf8c6c3
code: none read (GAPBS, Ligra, Galois of 2015)
read: full
read_parts: [§I–X, Table I, Figs. 1–15]
retrieved: 2026-11-30
area: r2-kernels
cites: [beamer-2015-gap, shun-2013-ligra, nguyen-2013-galois]
cited_by: [beamer-2017-propagation]
found_via: citegraph r2-kernels-seeds.tsv (rank 138)
```

**Problem and contract.** What limits optimized shared-memory graph codes (GAPBS, Ligra,
Galois; BFS with parents, SSSP, PageRank, CC, BC) on a two-socket server: memory
bandwidth, latency, the instruction window, TLB, NUMA or SMT.

**How it works.** A parallel pointer-chase microbenchmark sets the ceilings (latency,
outstanding misses, window, page size); performance counters (PCM, PAPI) place 75
workload runs against them; a model MLP = min(MLP_max, window/IPM + 1).

**Results, with their conditions.** 2 × E5-2667 v2 (8 cores, 3.3 GHz, Turbo off), 25 MB
L3, 128 GB DDR3-1600; graphs road, twitter, web (.sk), kron and uniform (Table I).
- No graph run reaches the 10 outstanding misses per core the hardware supports; most are
  limited by the 168-entry reorder buffer because L3 hits make misses rare (§V,
  Fig. 6). Full use of memory bandwidth "could improve performance by 1.3–47× (median
  2.4×)" (§VI, an upper bound from the linear model, not a measured gain).
- Page size (Fig. 8, GAPBS, one thread): 4 KB pages only are ≥ 10% slower than THP in
  19/25 cases; 1 GB pages are ≥ 10% faster than THP in only 4/25.
- NUMA, interleaved: median 1.16× slowdown (Fig. 12). SMT: most gains < 1.5× (Fig. 13).

**Limits.** Ivy Bridge (2013); Zen 4 has a 320-entry reorder buffer and more outstanding
misses per core, so the window limit moves. Single-socket results are a subset of a
two-socket study. The 2.4× is a model bound.

**Takeaways for Everygraph.**
- P0 (is our Friendster pull bandwidth- or latency-bound?): the prior from this work is
  latency/window-bound, with idle bandwidth. That makes P3 (software prefetch a fixed
  distance ahead) worth running and gives it a ceiling to compare with.
- P4 (huge pages): THP is already `always` on this machine (harness records); the prior is
  that 4 KB pages cost ≥ 10% and 1 GB pages rarely gain. P4 should test `madvise`
  against `always` only where the product might run without THP, not chase 1 GB pages.
- Where: P0, P3, P4 in synthesis § 5.

**Safe claims and do-not-claim.**
- Safe: "On an Ivy Bridge server, optimized graph codes left memory bandwidth unused; the
  reorder buffer limited outstanding misses (Beamer et al. 2015)."
- Do not claim: that our kernels are latency-bound, or a 2.4× gain on any machine.

**Citation leads.** Beamer's thesis (2016); "Analysis and Optimization of the Memory
Hierarchy for Graph Processing Workloads" (HPCA'19, hardware); "The Implications of Page
Size Management on Graph Analytics" (IISWC'22, missing).

**Decision proposed.** adopt as the prior for P0, P3 and P4 (no new experiment).

## beamer-2017-propagation

```yaml
title: "Reducing PageRank Communication via Propagation Blocking"
authors: Scott Beamer, Krste Asanović, David Patterson
year: 2017
venue: IPDPS 2017
doi: 10.1109/IPDPS.2017.112
fulltext: http://scottbeamer.net/pubs/beamer-ipdps2017.pdf
local: /home/tux/graphlab/papers/kernels/2017-beamer-propagation-blocking.pdf sha256:01b540bcc89ca0b886415d9b30cfd0dab65357925044db54f52df93937f2e579
code: none public with the paper (GAP has no PB kernel)
read: full
read_parts: [§I–IX, Alg. 1–3, Tables I–III, Figs. 1–11; read in full by the area author on 2026-11-30 (continuation round)]
retrieved: 2026-11-30
record: crossref:10.1109/IPDPS.2017.112 (openalex:W2730999914)
cites: [beamer-2015-gap]
cited_by: [lakhotia-2018-pcpm, lakhotia-2020-gpop]
area: r2-kernels
```

**Problem and contract.** PageRank (pull baseline from GAP) on graphs whose vertex values
exceed the cache. Same arithmetic, different memory traffic.

**How it works.** Two phases per iteration (§IV). Binning: a push over the out-lists
appends (contribution, destination) pairs to bins, each bin a contiguous range of
destinations whose slice of the sums fits in cache. Accumulate: each bin is read and
added into its slice. Deterministic propagation blocking (DPB): the destination ids are
the same every iteration, so they are stored once; only contributions are written per
iteration, which halves the binning writes. Bin width 512 KB is "typically the fastest"
(§IV, Fig. 10).

**Results, with their conditions.** 2 × 8-core Xeon (Ivy Bridge), 16 threads, 2 × 25 MB
LLC. Table I: friend = 124.8 M vertices, 3,612.1 M edges (the SNAP edges with sparse ids:
59 M more vertices than SNAP's compacted 65.6 M). Table III, per iteration:
- friends: pull 3.72 s, 3,285.2 M line reads, 219.7 M line writes; PB 2.16 s;
  DPB 2.12 s, 769.9 M reads, 541.9 M writes. DPB moves 1,312 M lines against 3,505 M
  (2.67× less, arithmetic) and is 1.75× faster.
- twitter (61.6 M, 1,468.4 M): pull 1.02, DPB 0.69 s (1.48×).
- web (good order): pull 0.44, DPB 0.45 s: no gain.
- PB and DPB execute about 4× the instructions of the pull (§V text, Table III columns).
- Pull moves 3,285 M lines for 3,612 M edges: 0.91 lines read per edge.

Also checked in the full read: the baseline is GAP's pull, validated as faster than CSB,
Galois, GraphMat and Ligra on urand (Table II: 2.49 s vs 3.75–5.06 s). Times exclude bin
allocation and blocking (§VI). Implementation (§VII): bin widths are powers of two; each
thread owns its own set of bins over a static, edge-balanced source range; bins are
written with AVX non-temporal stores through cache-line buffers; the accumulate phase
uses software prefetch and dynamic vertex ranges. The paper's own rule (§VI-C): pull for
high-locality graphs, cache blocking for dense graphs with few vertices, DPB for large
sparse graphs (DPB beats CB below directed degree 36 at 128 M vertices, Fig. 8).

**Limits.** Memory: one or two words per edge of bins (§IV). No aggregation per source
and partition, so it writes one value per edge (GPOP/PCPM write one per PNG entry).
Two-socket machine.

**Takeaways for Everygraph.** PB is the simpler cousin of the partition-centric layout.
With fixed bins per source chunk read in chunk order, each destination still receives its
contributions in ascending source order, so it is deterministic (sota-kernels § 4 item 5
says the same). On SNAP Friendster, where only half of the entries aggregate even at
262,144-node parts (`counts/png-count.md`), PB and PCPM write a similar number of values;
PCPM's advantage there is smaller than on twitter (inference from the counts).
- Where: the #22 prototype, as the baseline variant of the same experiment.
- Cheapest falsifiable test: the GPOP prototype with aggregation switched off is PB.
- Determinism note from §VII: per-thread bins over static source ranges give a fixed
  order only for a fixed thread count. Our form must use fixed source chunks that do
  not depend on the thread count (bins per chunk, read in chunk order).
- Cross-paper scale check (not a ratio): on the same twitter graph, GAP's pull here takes
  1.02 s per iteration (E5-2667 v2, 3.3 GHz) and PCPM's own pull 1.83 s (E5-2650 v2,
  2.6 GHz; lakhotia-2018-pcpm Table 5). PCPM's 4.1× is therefore over a pull about 1.8×
  slower than GAP's.

**Safe claims and do-not-claim.**
- Safe: "GAP's pull PageRank on Friendster read 0.91 cache lines per edge, and
  deterministic propagation blocking cut the traffic 2.67× and the time 1.75× on a
  2 × 8-core Ivy Bridge (Table III)."
- Do not claim: the same factor for SNAP Friendster with compacted ids (their friend has
  124.8 M ids) or for our machine.

**Citation leads.** Buono et al. (ICS'16); Cagra (zhang-2018-graphit's segmenting);
radix-partitioned joins (the database analogy of §IV); citers on SpMV binning.

**Decision proposed.** experiment, as one arm of the #22 prototype.

## besta-2021-graphminesuite

```yaml
title: GraphMineSuite: Enabling High-Performance and Programmable Graph Mining Algorithms with Set Algebra
authors: Maciej Besta, Zur Vonarburg-Shmaria, Yannick Schaffner, Leonardo Schwarz, et al., Torsten Hoefler
year: 2021
venue: PVLDB 14(11)
doi: 10.14778/3476249.3476252
arxiv: 2103.03653
record: crossref:10.14778/3476249.3476252
local: /home/tux/graphlab/papers/r2-kernels/2021-besta-gms.pdf sha256:1d80d321d136967ad4dfc6710e62de07653f79a1f45499da92e22087cbe1f172
read: partial
read_parts: [§1, §4.1, §5, §6, §8] (delegated to a helper)
retrieved: 2026-11-30
area: r2-kernels
cites: [aberger-2016-emptyheaded, jamshidi-2020-peregrine, shun-2015-triangles]
cited_by: []
```

**Problem and contract.** Not covered at this read depth.

**How it works.** A mining benchmark and a set-algebra API (union, intersect, diff, with count-only variants) over Roaring, sorted and hash sets.

**Results, with their conditions.** Not covered at this read depth.

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** Count-only intersection (no materialization) is the right shape for the TC/LCC inner loop.

**Safe claims and do-not-claim.** Do not cite a TC speed figure from it (none in the main text).

**Citation leads.** Not covered at this read depth.

**Decision proposed.** monitor.

## blelloch-2012-internaldet

```yaml
title: Internally Deterministic Parallel Algorithms Can Be Fast
authors: Guy E. Blelloch, Jeremy T. Fineman, Phillip B. Gibbons, Julian Shun
year: 2012
venue: PPoPP 2012
doi: 10.1145/2145816.2145840
record: crossref:10.1145/2145816.2145840
local: /home/tux/graphlab/papers/kernels/2012-blelloch-internally-deterministic.pdf sha256:64e6a0dafec7593150d6c1c688a4e066640b51d180738a60cf0be65422d3f126
read: full
read_parts: [§1–7, Figs. 3–7, Tables 2–3] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: [dhulipala-2020-connectit, fedorov-2023-detunionfind, shun-2013-priorityupdate, shun-2014-phasehash, nguyen-2014-detgalois]
```

**Problem and contract.** Not covered at this read depth.

**How it works.** Nested parallelism, commutative linearizable operations and deterministic reservations. Deterministic BFS: frontier vertices priority-write their position to unvisited neighbours; the same tree as a sequential queue BFS.

**Results, with their conditions.** 4 × X7560 (32 cores, 64 hyper-threads), median of 3. BFS deterministic vs nondeterministic at 64 hyper-threads (Table 3c): random-local 0.255 vs 0.226 s; rMat 0.345 vs 0.294; 3D grid 0.343 vs 0.322 (1.07–1.17×; 1.17–1.50× on one thread). MIS: deterministic faster (0.047 vs 0.051).

**Limits.** 2012 hardware, small graphs, BFS not direction-optimizing.

**Takeaways for Everygraph.** Deterministic BFS parents cost ≤ 1.2× here; our 5.4× gap to GAP has another cause (see beamer-2015-gap). Evidence for the determinism ADR (D14).

**Safe claims and do-not-claim.** Safe: "deterministic BFS trees cost about 1.1× on 64 hyper-threads (PPoPP'12)." Do not generalize to direction-optimizing BFS.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** adopt as evidence in the determinism ADR.

## blelloch-2020-parlaylib

```yaml
title: ParlayLib – A Toolkit for Parallel Algorithms on Shared-Memory Multicore Machines
authors: Guy E. Blelloch, Daniel Anderson, Laxman Dhulipala
year: 2020
venue: SPAA 2020 (brief announcement)
doi: 10.1145/3350755.3400254
record: openalex:W3041215255
local: /home/tux/graphlab/papers/kernels/2020-blelloch-parlaylib.pdf sha256:9787fcd74561c0618115df0c7fe42f4b773bc4fb36f1bc18377c4bac65f10915
code: https://github.com/cmuparlay/parlaylib @ 5101769 (MIT), cloned to scratch/competitors/parlaylib
read: full
read_parts: [paper; sequence_ops.h:197, random.h:56, collect_reduce.h:53] (delegated to a helper)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: []
```

**Problem and contract.** Not covered at this read depth.

**How it works.** Sequences, delayed sequences, primitives with bounds, work stealing, automatic granularity by a ≥ 1 µs time probe.

**Results, with their conditions.** 72-core machine: 1.43× over ParallelSTL on average.

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** Determinism by code: reduce blocks = max(1024, 4√n), a function of n only (bit-stable across threads); counter-based RNG per index; collect_reduce blocks depend on the worker count (not stable); granularity by timing. Audit rule for us: hash every float result at 1, 2, 7 and 16 threads (the determinism crate does this for kernels; extend it to the planner and community).

**Safe claims and do-not-claim.** Not covered at this read depth.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** adopt the patterns (n-only blocking, counter RNG); experiment: extend the thread-count hash test.

## boldi-2013-hyperball

```yaml
title: In-Core Computation of Geometric Centralities with HyperBall: A Hundred Billion Nodes and Beyond
authors: Paolo Boldi, Sebastiano Vigna
year: 2013
venue: ICDM Workshops 2013 (not Internet Mathematics)
doi: 10.1109/ICDMW.2013.10
arxiv: 1308.2144
record: crossref:10.1109/icdmw.2013.10
local: /home/tux/graphlab/papers/approx-rust/2013-boldi-hyperball.pdf sha256:4f28187dc175af6ed1f3dc09592c2bb436989c22f82aca9b39919918264e624c
code: webgraph-rs algo/src/distances/hyperball.rs @ e143cbc8f08e7f2e2fa3d604544e159c2bb674f9 (MIT OR Apache-2.0)
read: full
read_parts: [§I–IX, Algs. 1–2, Tables I–III, Fig. 1; hyperball.rs:1–130, 200–460] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [cohen-2014-ads-hip]
cited_by: [inariba-2017-rrb]
```

**Problem and contract.** Approximate ball sizes for all nodes and from them closeness, Lin, harmonic and discounted centralities; RSD per counter ≤ 1.06/√p; no proven bound on differences of balls.

**How it works.** One HyperLogLog counter per node; B(x, t+1) = ∪ B(y, t) ∪ {x} by register max; a Jacobi double buffer; per-node f64 sums; run until no counter changes. About 16 B per node at p = 16; compressed memory-mapped graph. webgraph-rs: ping-pong arrays or a disk spill store; systolic mode (transpose, only changed nodes after 3/4 stable).

**Results, with their conditions.** Kronecker 177 K nodes / 1.98 G arcs, p = 64: 23 s per iteration on a 32-core Opteron (Table I). ClueWeb09 (4.78 G nodes, 7.94 G arcs), 40 × E7-4870, about 200 iterations: p = 16 73 GiB 96 min; p = 64 234 GiB 141 min (Table III). Wikipedia, 100 runs: harmonic/closeness error close to the single-counter RSD (Fig. 1).

**Limits.** No error bound for harmonic or closeness; iterations = diameter; systolic mode makes access random; RRB (inariba-2017-rrb, read in full) asserts that HyperBall's centrality estimates are biased but shows no measurement; it gives an unbiased in-RAM alternative with a proven bound (T17).

**Takeaways for Everygraph.** #52's choice holds: register max-union is order-free, so with a double buffer, stop-on-stabilization and per-node sums in hop order the result is bit-identical across threads and regimes; one sequential scan per iteration fits semi-external runs; Oasis-style destination partitions handle counters over budget. No catalog ships it (catalogs.md). webgraph-rs is a permissive Rust reference.

**Safe claims and do-not-claim.** Safe: "the RSD bound holds per ball size." Do not claim harmonic centrality within 1.04/√m.

**Citation leads.** HyperANF (WWW'11); UltraLogLog; Akiba–Yano KDD'16; RRB (AAAI'17); GPU HyperBall (arXiv 2604.08374).

**Decision proposed.** adopt as #52 plans (after 0.1 under the no-approximation rule).

## borassi-2016-kadabra

```yaml
title: KADABRA is an ADaptive Algorithm for Betweenness via Random Approximation
authors: Michele Borassi, Emanuele Natale
year: 2016 (ESA); 2019 (JEA)
venue: ESA 2016; ACM JEA 24
doi: 10.1145/3284359
arxiv: 1604.08553
record: crossref:10.1145/3284359
local: /home/tux/graphlab/papers/approx-rust/2016-borassi-kadabra.pdf sha256:6e42bfafd925bb6186254a3a4d621671775c7dac9fe767425c3f7d057a63fa86
code: https://github.com/natema/kadabra @ cd10b4b5a87c1d1382010d4d122e31494e85d12b (Apache-2.0); NetworKit port in icebug @ 3299989
read: full
read_parts: [§1–6, Algs. 1–3, App. B–D, Figs. 1–4; Sp_sampler.cpp (backtrack_path re-checked by the area author), Rand_gen.cpp; icebug KadabraBetweenness.cpp:1–647] (delegated to a helper)
retrieved: 2026-11-30
area: r2-kernels
cites: [brandes-2001-betweenness]
cited_by: [pellegrina-2021-silvan, cousins-2021-bavarian, vandergrinten-2019-parallel-adaptive]
```

**Problem and contract.** Betweenness with an additive (λ, δ) guarantee for all nodes, and a top-k mode.

**How it works.** Sample (s, t), balanced bidirectional BFS, take one shortest path, add integer hits; adaptive stop with per-node bounds, capped by the Riondato–Kornaropoulos sample count. About √m edges per sample empirically; the theorem gives n^{(4−β)/2} for power laws.

**Results, with their conditions.** 48-core E7-8857 v2, λ = 0.005, 30 mostly small graphs: about 100× (undirected) and 70× (directed) faster than RK, while the sample-count gain is only 1.79× / 2.05×. No orkut.

**Limits.** **A bias in the public code, read and not run:** in `backtrack_path` the running total adds `n_paths[v]` (a fixed endpoint) instead of the predecessor's `n_paths[w]` (kadabra-orig src/Sp_sampler.cpp:182, read by the area author); the same line is in SILVAN (src/Sp_sampler.cpp:256) and NetworKit (KadabraBetweenness.cpp:625, per the helper). Predecessors are then not chosen in proportion to their path counts where several shortest paths exist. NetworKit also has an unreduced `sum +=` in an OpenMP loop (helper). A 32-bit LCG and rand() seeds; not deterministic.

**Takeaways for Everygraph.** Reimplement the design with an RNG keyed by (seed, sample index), stop tests at fixed global sample counts and the m2-26 math; never use the public codes as an oracle; validate against exact Brandes. Test of the bias: on a grid, sampler hit frequencies over 10^6 samples vs exact Brandes. #52 corrections: the 100× holds on small graphs; √m per sample is empirical.

**Safe claims and do-not-claim.** Do not claim "100× faster" without the small-graph condition, or √m per sample as a theorem.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** adopt the design, reimplemented; reject the reference codes as an oracle.

## brandes-2001-betweenness

```yaml
title: A Faster Algorithm for Betweenness Centrality
authors: Ulrik Brandes
year: 2001
venue: Journal of Mathematical Sociology 25(2)
doi: 10.1080/0022250X.2001.9990249
record: crossref:10.1080/0022250X.2001.9990249
fulltext: https://kops.uni-konstanz.de/bitstream/handle/123456789/5739/algorithm.pdf (repository preprint)
local: /home/tux/graphlab/papers/r2-kernels/2001-brandes-betweenness.pdf sha256:3d55ded75164d66bf735ae37bdd60be09b8b53591deba5f89671f28dcc529bfa
read: full
read_parts: [§1–5, Alg. 1, Theorems 6–8] (delegated to a helper)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: []
```

**Problem and contract.** Not covered at this read depth.

**How it works.** Dependency accumulation: O(nm) unweighted, O(nm + n² log n) weighted, O(n + m) space.

**Results, with their conditions.** Not covered at this read depth.

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** The exact oracle for #52's acceptance graphs; for a stable oracle, sum predecessors in CSR order and sources in id order with σ in u128.

**Safe claims and do-not-claim.** Not covered at this read depth.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** adopt as a test oracle.

## chen-2021-sandslash

```yaml
title: Sandslash: A Two-Level Framework for Efficient Graph Pattern Mining
authors: Xuhao Chen, Roshan Dathathri, Gurbinder Gill, Loc Hoang, Keshav Pingali
year: 2021
venue: ICS 2021
doi: 10.1145/3447818.3460359
arxiv: 2011.03135
record: crossref:10.1145/3447818.3460359
local: /home/tux/graphlab/papers/r2-kernels/2020-chen-sandslash.pdf sha256:dad45353596894887a6518a090038f61f25ca95794d6b2f2a4e394338e72c9d4
read: partial
read_parts: [§1–6, Tables 3–7, 9] (delegated to a helper)
retrieved: 2026-11-30
area: r2-kernels
cites: [jamshidi-2020-peregrine, aberger-2016-emptyheaded, shun-2015-triangles]
cited_by: []
```

**Problem and contract.** Not covered at this read depth.

**How it works.** Not covered at this read depth.

**Results, with their conditions.** 4 × Gold 5120, 56 threads, preprocessing excluded (Table 5), triangles: orkut Sandslash 1.8 s, GAP 2.7, Peregrine 7.3; Friendster 44.9, 77.0, 100.3; Twitter40 57.2, 65.8, –.

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** An independent same-machine check that DAG orientation beats on-the-fly symmetry breaking.

**Safe claims and do-not-claim.** Not covered at this read depth.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** monitor.

## chen-2025-fcpc-bfs

```yaml
title: An Efficient Implementation of Parallel Breadth-first Search
authors: Pao-I Chen, Tsung-Wei Huang
year: 2025
venue: FCPC'25 (1st FastCode Programming Challenge, PPoPP), pp. 8–13
doi: 10.1145/3711708.3723443
record: crossref:10.1145/3711708.3723443
fulltext: ACM (CC-BY 4.0), supplied in /home/tux/graphlab/papers/found/ (found.tsv)
local: /home/tux/graphlab/papers/r2-kernels/2025-chen-fcpc-bfs.pdf sha256:667c366d2eed1fefd3590616d9b38a8a52560b036a0d4dbb135b47e9427fe459
code: Taskflow repository, benchmarks folder (not read)
read: full
read_parts: [§1–5, Alg. 1–3, Table 1]
retrieved: 2026-11-30
area: r2-kernels
cites: [beamer-2012-dobfs]
cited_by: []
```

**Problem and contract.** BFS distances (no parents) on the Speedcode contest platform.

**How it works.** Direction-optimizing BFS with one switch rule: bottom-up when the list of
unvisited nodes R is shorter than |Q| × (average degree); R is built lazily at the first
bottom-up step and shrinks at each bottom-up step, so a bottom-up step scans only
unvisited nodes. Top-down claims nodes with CAS. Per-thread queues; dynamic scheduling
bottom-up, static top-down.

**Results, with their conditions.** Table 1, Speedcode (machine not stated), geomean over
8 graphs: 48.31 ms against 66.87 ms for GAP-style BD-BFS (1.38×). Social network
(4.9 M, 85.8 M): 13.57 vs 20.04 ms. Road graphs gain most (210 → 160 ms).

**Limits.** Distances only; CAS makes the visit owner schedule-dependent, so parents would
not be deterministic. Unknown machine and thread count. Contest paper, 4 pages.

**Takeaways for Everygraph.** The remainder list is a cheap idea for our bottom-up step:
scan only unvisited nodes instead of the whole bitmap. It does not change the parent
question of T5. Where: P2 as an optional arm. Cost: one list of unvisited ids (4 B per
node at the first bottom-up step).

**Safe claims and do-not-claim.** Safe: "a remainder list of unvisited nodes made a
direction-optimizing BFS 1.38× faster than the GAP-style baseline on the FCPC'25
platform." Do not claim: a parent-producing or deterministic variant.

**Citation leads.** None beyond Beamer 2012.

**Decision proposed.** monitor.

## chen-2026-rebo

```yaml
title: Rebo (hybrid partition-centric / vertex-centric PageRank-style processing)
authors: Chen, Chung
year: 2026
venue: IPDPS 2026
doi: 10.1109/IPDPS65963.2026.00088
record: crossref:10.1109/IPDPS65963.2026.00088
read: abstract
read_parts: [abstract] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: []
```

**Problem and contract.** Not covered at this read depth.

**How it works.** Not covered at this read depth.

**Results, with their conditions.** Partition-centric dense blocks plus a vertex-centric remainder; claims 1.54× over "the second-best framework" (baselines unknown).

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** Same family as iHTL (hub part partition-centric, rest pull); relevant to the #22 prototype's arms.

**Safe claims and do-not-claim.** Not covered at this read depth.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** missing (paywalled); monitor.

## cohen-2014-ads-hip

```yaml
title: All-Distances Sketches, Revisited: HIP Estimators for Massive Graphs Analysis
authors: Edith Cohen
year: 2014 (PODS); 2015 (TKDE)
venue: PODS 2014; IEEE TKDE 27(9)
doi: 10.1145/2594538.2594546
arxiv: 1306.3284
record: crossref:10.1145/2594538.2594546
local: /home/tux/graphlab/papers/approx-rust/2014-cohen-ads-hip.pdf sha256:2f6592b9b2c3440f3a30543b7f077aa1f2fefe2163f4c2db506c2b62a18d3bba
read: partial
read_parts: [§1–3, §5.6, Fig. 3, App. B.1–B.5; estimator proofs skimmed] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [boldi-2013-hyperball]
cited_by: [yang-2025-oasis]
```

**Problem and contract.** Not covered at this read depth.

**How it works.** Unbiased HIP estimators from all-distances sketches (k·ln(n/k) entries per node); a limited DP keeping k registers is exactly ANF/HyperANF, and HIP applies to it; ties at equal distance broken by edge-scan order (App. B.3).

**Results, with their conditions.** Simulations only: HIP below HyperLogLog's NRMSE for k = 16/32/64.

**Limits.** Full ADS memory 30–60× the graph (Oasis).

**Takeaways for Everygraph.** Confirms HyperBall over ADS for #52. HIP-on-HyperBall needs a fixed tie-break inside each iteration to stay bit-identical; its unbiasedness under that rule is unproven (an open question).

**Safe claims and do-not-claim.** Do not claim HIP drops into HyperBall deterministically.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** defer (a later #52 experiment).

## cousins-2021-bavarian

```yaml
title: Bavarian: Betweenness Centrality Approximation with Variance-Aware Rademacher Averages
authors: Cyrus Cousins, Chloe Wohlgemuth, Matteo Riondato
year: 2021
venue: KDD 2021
doi: 10.1145/3447548.3467354
record: crossref:10.1145/3447548.3467354
fulltext: http://bigdata.cs.brown.edu/bavarian.pdf
local: /home/tux/graphlab/papers/approx-rust/2021-cousins-bavarian.pdf sha256:c5ab026b01f3a0b39401bcc869a226b392138146a39aebd42b94e3f6e7395888
read: full
read_parts: [§1–5, Table 1, Figs. 1–2; proofs not checked] (delegated to a helper)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: [pellegrina-2021-silvan]
```

**Problem and contract.** Not covered at this read depth.

**How it works.** k-MCERA over rk, ab and bp estimators; a fixed progressive schedule.

**Results, with their conditions.** Largest graph 3 M edges.

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** Not covered at this read depth.

**Safe claims and do-not-claim.** Do not use its times as large-graph evidence.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** monitor (SILVAN's theory reference).

## dantonio-2025-adamw

```yaml
title: Relax and don't Stop: Graph-aware Asynchronous SSSP
authors: Marco D'Antonio, Kåre von Geijer, Thai Son Mai, Philippas Tsigas, Hans Vandierendonck
year: 2025
venue: FCPC@PPoPP 2025
doi: 10.1145/3711708.3723446
record: crossref:10.1145/3711708.3723446
fulltext: QUB research portal copy (CC BY 4.0)
local: /home/tux/graphlab/papers/kernels/2025-dantonio-adamw.pdf sha256:3f097c190d50c1987322ee85bfed8deb293bc6d2352dc42b13b6e9fe619d90f8
read: full
read_parts: [§1–6, Tables 1–2, Figs. 1–3] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [dong-2021-rho-stepping, williams-2021-engineering-multiqueues, postnikova-2022-smq, zhang-2024-mbq, zhang-2020-ordered-graphit, meyer-1998-delta-stepping]
cited_by: [dantonio-2026-mind-the-gap]
```

**Problem and contract.** Not covered at this read depth.

**How it works.** Sample 100,000 weights; use Wasp if average degree > 8 or mean/median < 2, else a MultiQueue; Δ = median(W)/d if d > 8, else T·median(W)/d; leaves not re-queued when > 10% of vertices; bidirectional relaxation for neighbourhoods within one cache line.

**Results, with their conditions.** 2 × EPYC 7713, 128 threads, 8 FCPC graphs: preprocessing 0.012–0.067 s (8.8% of SSSP time on average); close to each scheduler tuned per graph (Fig. 3, log scale); FCPC winner, 150.9 vs 52.6 M edges/s geomean for the runner-up.

**Limits.** Competition paper; figures only; asynchronous.

**Takeaways for Everygraph.** Δ = median(sampled w) / average degree is a cheap default for our Δ*-like kernel; with a fixed-seed sample and without the thread-count factor T it is data-only, so only speed depends on the machine. Test: heuristic Δ vs swept best Δ on orkut, road-USA and a natural-weight graph.

**Safe claims and do-not-claim.** Do not generalize beyond the 8 graphs and 128 threads.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** experiment: the default-Δ heuristic (without T).

## dantonio-2025-wasp

```yaml
title: Wasp: Efficient Asynchronous Single-Source Shortest Path on Multicore Systems via Work Stealing
authors: Marco D'Antonio, Thai Son Mai, Philippas Tsigas, Hans Vandierendonck
year: 2025
venue: SC 2025, 2109–2125
doi: 10.1145/3712285.3759872
record: crossref:10.1145/3712285.3759872
fulltext: https://research.chalmers.se/publication/549745/file/549745_Fulltext.pdf (CC BY 4.0; ACM returns 403 to scripts)
local: /home/tux/graphlab/papers/r2-kernels/2025-dantonio-wasp.pdf sha256:54659c9db12c8f9751ec83ebefdee8f65e3e473df1ffbb6b906cbc394ed09068
code: https://github.com/DIPSA-QUB/wasp @ 7dc65fbbb2cee97ad0fb0d00bedb954b105824e9 (BSD-3-Clause, a GAP fork)
read: full
read_parts: [abstract, §1–7, Figs. 4–8, Tables 2–4, App. A; src/sssp.cc, src/bfs.cc, include/bucketing/*.h, containers/chunk.h, leaves.h] (delegated to the gaps reader)
retrieved: 2026-11-30
area: r2-kernels
cites: [beamer-2015-gap, dong-2021-rho-stepping]
cited_by: []
```

**Problem and contract.** SSSP distances (no parents), non-negative weights, int32 or float32 builds (no f64).

**How it works.** Per-thread Δ-buckets of 64-vertex chunks; the current bucket is a Chase–Lev deque; no barriers: an idle thread steals full chunks tier by tier (NUMA) only from victims whose current level ≤ its own next level. Relaxation by CAS-min. Leaf pruning (degree-1 vertices never pushed), splitting lists > 2^20 entries, pull-before-push for degree ≤ 8 (undirected). Δ default 1.

**Results, with their conditions.** 2 × EPYC 7713 (128 cores) and 2 × Xeon Gold 6438Y+ at 128 threads, one source, integer weights 1–255 except natural-weight graphs, Δ tuned per code and graph. Table 2, geomean speed-up of Wasp: 1.67× over Δ*-stepping, 1.83× over GAP, 3.86× over GBBS, 2.19× over ρ-stepping (EPYC), inflated by Mawi (21–382×). Fig. 5a (EPYC): orkut Wasp 0.10 s, Δ* 0.11, GAP 0.13; Friendster (68.3 M, 2.58 B) 1.49 vs GAP 1.72; Road-USA 0.10 vs GAP 0.22, GBBS 5.13. The text says Wasp "starts slow" with few threads and catches GAP at about 16 threads or more (Fig. 6).

**Limits.** Two-socket servers, no 16-thread headline data; integer weights; no parents; no f64; a linear bucket scan per advance (inference: quadratic in levels per thread with Δ = 1); stale BFS code with racy parents.

**Takeaways for Everygraph.** On social graphs at our scale Wasp is unlikely to beat GAP much (1.3–1.4× at 128 threads, parity near 16). Its three schedule-free optimizations (leaf pruning, list splitting, pull-before-push for small degrees) can be tried in our synchronous `sssp.rs` behind a flag. Distances are schedule-independent, also in floats if every addition uses the same precision (inference: the least fixed point of a monotone rounded relaxation); parents by a deterministic pull post-pass. Run it as a same-machine reference (int32/float32 builds) on orkut, twitter-sym and an OSM road; drop the asynchronous idea for social graphs if it is under 1.15× over GAP there.

**Safe claims and do-not-claim.** Safe: "Wasp reports 2.2× geomean over tuned baselines at 128 threads, mostly from road and hub-dominated graphs (SC'25 Table 2)." Do not claim a gain at 16 threads or on social graphs.

**Citation leads.** AdaMW (FCPC'25); Toward efficient asynchronous SSSP (IPDPSW'25, 10.1109/IPDPSW66978.2025.00220).

**Decision proposed.** experiment: a same-machine reference run; trial the three optimizations in sssp.rs; do not port the scheduler.

## dantonio-2026-mind-the-gap

```yaml
title: Mind the Gap: The Disconnect Between Synthetic and Natural Edge Weights in Parallel Single-Source Shortest Path
authors: Marco D'Antonio, Thai Son Mai, Hans Vandierendonck
year: 2026
venue: IISWC 2026
doi: 10.1109/IISWC71020.2026.00034
arxiv: 2607.26821
record: crossref:10.1109/IISWC71020.2026.00034
fulltext: https://arxiv.org/pdf/2607.26821v2
local: /home/tux/graphlab/papers/kernels/2026-mind-the-gap-sssp.pdf sha256:9a22cbdcc8700ca653cda23094ab81598d1fd827e5da39157cdb1bd1f452dde3
read: full
read_parts: [§I–VII, Tables I–III, Figs. 1–6] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [dong-2021-rho-stepping, meyer-1998-delta-stepping, zhang-2020-ordered-graphit, williams-2021-engineering-multiqueues, postnikova-2022-smq, zhang-2024-mbq, nguyen-2013-galois, dantonio-2025-wasp]
cited_by: []
```

**Problem and contract.** Do synthetic weights give the same SSSP rankings and best Δ as natural weights? 17 natural-weight graphs: 8 OSM road graphs (up to planet: 412 M nodes, 532 M edges), protein similarity, mawi, coauthorship, colisten-spotify, moliere (6.7 B edges); mostly float32 weights.

**How it works.** Distribution fits (log-normal body for all 17); 7 implementations (GAP, GBBS, Δ*, ρ, Wasp, MultiQueue, Bellman–Ford), each tuned over Δ = 2^-20 … 2^25.

**Results, with their conditions.** 2 × EPYC 7713, 128 cores, 22 sources. Sensitivity between synthetic and natural (Fig. 3b): GAP 1.94–2.98×, Δ* 1.60–2.38×, ρ 1.46–2.29×, MultiQueue 1.25–1.37×. Mean penalty of a badly tuned Δ under natural weights (Fig. 5): Wasp 4.92×, Δ* 4.23×, ρ 3.95×, GAP 2.69×, GBBS 1.97×. Best ρ is 2^13 on planet, 2^12 on isolates-sg1. Rankings can invert. GBBS gave wrong results for Δ < 1 on natural road weights.

**Limits.** Figures only, no absolute table; one machine; no parents.

**Takeaways for Everygraph.** Our SSSP benchmarks and claims must include natural weights (OSM roads plus one skewed graph); our weight generator should offer a log-normal body; zero-weight edges (moliere) and a 99%-leaf hub (mawi) are test cases for parent selection and leaf pruning. Test: our SSSP on central-america (3.6 M nodes) with natural vs uniform weights, default vs best Δ.

**Safe claims and do-not-claim.** Safe: "uniform synthetic weights can move the best Δ by orders of magnitude and invert rankings (IISWC'26)." Do not claim Δ-stepping always beats MultiQueues.

**Citation leads.** Bu, Kang, Shin on topology and weights; Walzer–Williams MultiQueue analysis (arXiv 2410.08714).

**Decision proposed.** adopt for benchmark design (natural-weight inputs, log-normal generator, zero-weight tests).

## dasari-2014-park

```yaml
title: ParK: An Efficient Algorithm for k-Core Decomposition on Multicore Processors
authors: Naga Shailaja Dasari, Desh Ranjan, Mohammad Zubair
year: 2014
venue: IEEE BigData 2014, 9–16
doi: 10.1109/BigData.2014.7004366
record: crossref:10.1109/BigData.2014.7004366
fulltext: owner download (IEEE Xplore), 2026-11-30
local: /home/tux/graphlab/papers/r2-kernels/2014-dasari-park.pdf sha256:200bb3499edcd62fef384291257fda336c79c31910df30f63f6d47a50187e058
read: full
read_parts: [§I–VI, Figs. 1–7, Table I]
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: [liu-2025-kcore]
```

**Problem and contract.** Core numbers on a shared-memory multicore. Batagelj–Zaversnik
(BZ) is O(n + m) but touches four arrays at random per step and does not parallelize.

**How it works.** `deg` starts at the degrees. Level l: a **scan** of all n entries
collects `curr = {v : deg[v] = l}`; then sub-levels: each vertex of `curr` decrements the
`deg` of neighbours above l, and a neighbour that drops to l joins `next` (Fig. 4).
O(kmax·n + m). Parallel (Fig. 5): contiguous chunks for the scan; `curr` split among
threads; atomic decrement with a re-increment when a race takes `deg` below l; appends
through per-thread buffers of b entries; a barrier after each scan and sub-level.

**Results, with their conditions.** 4-socket Xeon X7560 (32 cores), gcc -O3, OpenMP.
Sequential (Table I, init included): ParK vs BZ — com-Friendster (65.6 M nodes,
1.8 G edges) 158.68 s (scan 36.07 s) vs 981.58 s; com-Orkut 5.48 vs 18.02 s;
soc-LiveJournal1 3.04 vs 5.47 s; slower on wiki-Talk (0.45 vs 0.35 s: many shells with few
vertices, so the scans dominate). Cachegrind on LiveJournal: L3 misses 32 M vs 46 M.
Parallel: speed-up up to 21× at 32 threads on rmat-32-512; on Friendster it "does not
scale considerably" (Fig. 6): levels above 50 hold few vertices and many sub-levels, so
threads wait at barriers (Fig. 7).

**Limits.** Speed-ups only as plots; no comparison with other parallel codes (none
existed); the scan costs O(kmax·n), significant when kmax is large; barrier per
sub-level.

**Takeaways for Everygraph.**
- Confirms that the frontier moved past it: the two costs it names (a full scan per
  level; barrier-bound sub-levels in the sparse high levels of Friendster) are what Liu et
  al.'s bucketed active set and local queues remove, and our `kcore.rs` already follows
  Liu (`crates/everygraph-kernels/src/kcore.rs`, module comment). No change to T6.
- One point for the streamed k-core (T7, P8): ParK reads each node's list exactly once in
  total (2m edge reads), with only `deg` (4 B per node) as random state. A streamed
  variant that reads, per sub-level, only the lists of `curr` in id order would read m
  edges once in total but in as many partial passes as sub-levels; Friendster's high
  levels have many sub-levels. P8 can count sub-levels from our peel at no cost and
  compare with SemiCore*'s 62–63 full passes. An idea for P8's arms, not a takeaway.

**Safe claims and do-not-claim.** Safe: "ParK beat BZ sequentially by 6.2× on Friendster
on a 2010 Xeon (Dasari et al. 2014, Table I)". Do not quote its parallel numbers as
competitive today; Liu et al. 2025 Table 2 measures it on modern hardware.

**Citation leads.** PKC (Kabir and Madduri 2017); Julienne; Liu et al. 2025; Montresor
et al. 2013 (distributed h-index).

**Decision proposed.** none (not a frontier); P8 may add the sub-level count as an arm.

## davis-2019-graphblas1000

```yaml
title: Algorithm 1000: SuiteSparse:GraphBLAS: Graph Algorithms in the Language of Sparse Linear Algebra
authors: Timothy A. Davis
year: 2019
venue: ACM TOMS 45(4)
doi: 10.1145/3322125
record: crossref:10.1145/3322125
fulltext: repository preprint Doc/papers/toms_graphblas.pdf @ 6354c96
local: /home/tux/graphlab/papers/r2-kernels/2019-davis-graphblas1000.pdf sha256:60ef01f44185867a156a677ce66892c9e5db330d476cce3068d9a0fd85ebe2cc
read: partial
read_parts: [abstract, §1, §6] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: []
```

**Problem and contract.** Not covered at this read depth.

**How it works.** Not covered at this read depth.

**Results, with their conditions.** The library was sequential then; §6 compares triangle counting and 3-truss with tuned sequential and OpenMP codes on GraphChallenge graphs.

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** No bearing on our parallel kernels.

**Safe claims and do-not-claim.** Not covered at this read depth.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** none.

## davis-2023-graphblas1037

```yaml
title: Algorithm 1037: SuiteSparse:GraphBLAS: Parallel Graph Algorithms in the Language of Sparse Linear Algebra
authors: Timothy A. Davis
year: 2023
venue: ACM TOMS 49(3)
doi: 10.1145/3577195
record: crossref:10.1145/3577195
fulltext: author preprint in the official repository: https://raw.githubusercontent.com/DrTimothyAldenDavis/GraphBLAS/6354c96afd60aea20aa2d803f5ba0673079180fb/Doc/papers/toms_parallel_grb2.pdf
local: /home/tux/graphlab/papers/r2-kernels/2023-davis-graphblas1037.pdf sha256:3b03d613241fb8e5f42fe9d7c4d4db0fe7ed77ccb73050d6a443e425403240b3
code: https://github.com/DrTimothyAldenDavis/GraphBLAS @ 6354c96 (Apache-2.0); LAGraph @ 7543de1 (BSD-2)
read: partial
read_parts: [abstract, §1, §4.1, §4.2, §4.4, §9, §10 with Tables 5–6, §12; User Guide GrB_jit.tex first 80 lines; LAGraph LG_BreadthFirstSearch_SSGrB_template.c] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [beamer-2015-gap, szarnyas-2021-lagraph]
cited_by: []
```

**Problem and contract.** Not covered at this read depth.

**How it works.** A meta-algorithm maps every mxm/mxv/vxm to saxpy (push), dot (pull), scaling or transpose, with cost estimates; masked dot computes only entries in the mask; complemented masks exclude visited vertices; the "any" monoid returns any operand (benign race); terminal monoids stop early. LAGraph BFS: α = 8, β1 = 8, β2 = 512; parents by ANY_SECONDI: "Running the method twice can give a different, yet valid, BFS tree. If a deterministic result is desired, the min or max monoids can be used instead." The JIT (v8.0) came later and mainly targets user-defined types.

**Results, with their conditions.** Table 6, 1 × Xeon E5-2698 v4, 20 cores / 40 threads, GraphBLAS 7.1.2 + LAGraph 0.9.29 vs GAP, seconds GAP vs SuiteSparse: Twitter BFS 0.22 vs 0.40, PR 15.16 vs 17.07, CC 0.23 vs 1.43, SSSP 2.02 vs 7.50, TC 79.6 vs 225; Road BFS 0.25 vs 3.15, SSSP 0.21 vs 30.80. BC faster than GAP on Kron, Urand, Twitter. Davis attributes the BFS gap to no fusion of mxv + assign and to 64-bit indices.

**Limits.** One older machine; LAGraph was a draft then.

**Takeaways for Everygraph.** Not a speed frontier for any of our kernels. It states our design point exactly: a deterministic BFS parent is the min monoid (the smallest parent); "any" is the free nondeterministic choice. Usable as a correctness oracle (Apache-2.0).

**Safe claims and do-not-claim.** Safe: "SuiteSparse:GraphBLAS was 1.1–147× slower than GAP across the GAP kernels except BC (TOMS 2023, Table 6, 20 cores)." Do not claim the JIT changes this (not measured here).

**Citation leads.** Not covered at this read depth.

**Decision proposed.** no change; stays rejected as an engine; cite the any-vs-min text in the D14 rationale.

## demmel-2015-reprosum

```yaml
title: Parallel Reproducible Summation
authors: James Demmel, Hong Diep Nguyen
year: 2015
venue: IEEE Transactions on Computers 64(7)
doi: 10.1109/TC.2014.2345391
record: crossref:10.1109/TC.2014.2345391
local: /home/tux/graphlab/papers/kernels/2015-demmel-parallel-reproducible-sum.pdf sha256:dd272dd5d62d0acabdc3c1ea7b2c1ce6ce87c17aeee962c67de9bfd4f9ec2e91
read: partial
read_parts: [abstract, §1, §5 results, conclusion] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: []
```

**Problem and contract.** Not covered at this read depth.

**How it works.** Bitwise-reproducible sums for any order or split with one reduction of 6 doubles.

**Results, with their conditions.** About 7n flops instead of n; ≥ 3× slower than a plain sum locally; 20% slower at 1024 processes where communication dominates.

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** Our fixed lanes and n-defined blocks are the cheaper valid choice; binned summation only where a budget would change the reduction order.

**Safe claims and do-not-claim.** Not covered at this read depth.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** monitor; fallback only.

## dhulipala-2017-julienne

```yaml
title: Julienne: A Framework for Parallel Graph Algorithms using Work-efficient Bucketing
authors: Laxman Dhulipala, Guy E. Blelloch, Julian Shun
year: 2017
venue: SPAA 2017
doi: 10.1145/3087556.3087580
record: openalex:W2739409954
local: /home/tux/graphlab/papers/kernels/2017-dhulipala-julienne.pdf sha256:f2eeba7dda4fc8e44dd549c8b08de3d607784f956bfc4432d134557fdbfcd64e
code: ligra @ 8763202, ligra/bucket.h and apps/bucketing/ (MIT)
read: full
read_parts: [all] (delegated to a helper)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: []
```

**Problem and contract.** Not covered at this read depth.

**How it works.** Lazy buckets (makeBuckets, nextBucket, getBucket, updateBuckets): 128 open buckets plus an overflow bucket; updateBuckets by per-block histograms; edgeMapReduce.

**Results, with their conditions.** 4 × 18-core, 144 threads: orkut k-core 1.30 s; Δ-stepping 0.167 s vs GAP 0.294 s.

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** Our `Buckets::decreased` is getBucket. Open question for the budget: the stale copies held in open NodeLists; test by counting moves and held copies on orkut and twitter-sym k-core. The window plus overflow is the known answer for f64 SSSP bucket indices. The paper says blocks of 2048, the code 4096.

**Safe claims and do-not-claim.** Not covered at this read depth.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** reject as a replacement; monitor; experiment: the stale-copy count.

## dhulipala-2018-gbbs

```yaml
title: Theoretically Efficient Parallel Graph Algorithms Can Be Fast and Scalable
authors: Laxman Dhulipala, Guy E. Blelloch, Julian Shun
year: 2018 (SPAA); 2021 (TOPC 8(1))
venue: SPAA 2018; ACM TOPC 2021
doi: 10.1145/3210377.3210414; 10.1145/3434393
arxiv: 1805.05208
record: openalex:W2802440256 (SPAA); openalex:W3161374268 (TOPC)
fulltext: https://arxiv.org/abs/1805.05208v4
local: /home/tux/graphlab/papers/kernels/2018-dhulipala-gbbs.pdf sha256:5c3d105f85bf8ce9d1b574455aa7034b7636aa8cfe542610a3fc35e7fe7cb8ea
code: https://github.com/ParAlg/gbbs @ dbd1dcad582c0a316c5ba0d5524319d596dd82da (MIT)
read: full
read_parts: [§1–8, App. A, Alg. 1–18, Tables 1–12; benchmarks/BFS/NonDeterministicBFS/BFS.h:30–68, gbbs/edge_map_data.h:45–81,137–173, flags.h:8–19, macros.h:44–74, bucket.h:25–110, benchmark.h:100–135] (delegated to the frameworks reader)
retrieved: 2026-11-30
area: r2-kernels
cites: [shun-2013-ligra, shun-2015-ligraplus, dhulipala-2017-julienne, beamer-2015-gap]
cited_by: [dong-2024-pasgal, wheatman-2024-byo, wen-2025-practicalbfs, wang-2024-clusterbfs, dong-2023-semisort]
```

**Problem and contract.** 20 problems with PBBS-style specifications and proven work and depth bounds (Table 1), built on Ligra's edgeMap/vertexSubset and Julienne's buckets.

**How it works.** New primitives (§6): a work-efficient histogram (sampled heavy keys, then blocked buckets) that replaces fetch-and-add in k-core and densest subgraph (1.1–3.1×, 3.5× on ClueWeb k-core, Table 5); edgeMapBlocked, which packs only live neighbours per block (wBFS 1.7× on ClueWeb); hash-table multi-reachability for SCC; parallel byte-coded map, reduce, filter, pack and intersect. Code: one directory per problem and variant (`benchmarks/BFS/NonDeterministicBFS/{BFS.h,BFS.cc}`, 68 + 62 lines); `generate_main` builds one binary for every graph kind; edgeMap goes dense when |U| + Σdeg > m/20 (edge_map_data.h:141,173).

**Results, with their conditions.** 4 × 18-core E7-8867 v4, 144 hyper-threads, 1 TB, `numactl -i all`. com-Orkut (3.07 M nodes, 234 M adjacencies), Table 3: BFS 0.012 s, wBFS 0.095, connectivity 0.031, k-core 1.33, triangles 1.19, one PageRank iteration 0.018. Hyperlink2012-Sym (3.56 B nodes, 225.8 B adjacencies, about 1.5 B per edge compressed), Table 4: BFS 8.44 s, CC 25 s, k-core 184 s, triangles 1168 s. Table 8: orkut has 627,584,181 triangles, kmax 253, 5,667 peeling rounds.

**Limits.** BFS is nondeterministic. No memory model or budget. The PageRank benchmark is ambiguous (one iteration in §4.5, PageRank-Delta in §7.6). "Edges" in Table 2 are adjacency counts.

**Takeaways for Everygraph.** Determinism by code: sparse rounds race on CAS; dense rounds take the first frontier in-neighbour (`decodeBreakEarly`), our rule with sorted lists; `dense_parallel` splits hub lists and is nondeterministic. Memory: 16 B per node (`vertex_data`), 4 B per adjacency (×2 for asymmetric). The histogram is the candidate group-by primitive (primitives.md § 2 item 4), deterministic only with an n-defined split. edgeMapBlocked is a cheap win for sparse pushes whose output is much smaller than Σdeg; test: count Σdeg against live outputs in our SSSP push on orkut (> 5× → prototype). Tables 7–12 give reference values for tests (orkut triangles).

**Safe claims and do-not-claim.** Safe: "GBBS solves 20 problems with work–depth bounds and processed Hyperlink2012 at about 1.5 B per edge on one 72-core machine." Do not claim GBBS's PageRank is 20 Jacobi iterations, or any ratio against our 16-core numbers.

**Citation leads.** Shun et al. SPAA'14 (linear-work connectivity); Blelloch et al. SCC SPAA'16; GBBS GRADES-NDA'20 (10.1145/3398682.3399168); BYO.

**Decision proposed.** monitor (the reference framework); experiment: blocked sparse push for SSSP; histogram for k-core only with an n-defined split.

## dhulipala-2020-connectit

```yaml
title: ConnectIt: A Framework for Static and Incremental Parallel Graph Connectivity Algorithms
authors: Laxman Dhulipala, Changwan Hong, Julian Shun
year: 2020
venue: PVLDB 14(4) (VLDB'21)
doi: PVLDB 14(4) DOI not verified (an earlier guess resolved to another work); arXiv extended version read
arxiv: 2008.03909
record: s2:7230bfd908ad47e0c4cfb4fe8b90637ac03cc153 (OpenAlex budget exhausted)
fulltext: https://arxiv.org/abs/2008.03909v4
local: /home/tux/graphlab/papers/kernels/2020-dhulipala-connectit.pdf sha256:ea77fc46ff46c7a31b6c7dd55b6f7e5da7a9599a41fb1f4fac0f61cc2c33737f
code: https://github.com/ParAlg/gbbs benchmarks/Connectivity/ConnectIt @ dbd1dcad582c0a316c5ba0d5524319d596dd82da (MIT)
read: full
read_parts: [§1–6, Tables 1–5, 7, 8, Figs. 1–5, App. C.5, C.5.1, C.6, Alg. 14; App. B, C.1–C.4, D skimmed] (delegated to the connectivity reader)
retrieved: 2026-11-30
area: r2-kernels
cites: [sutton-2018-afforest, blelloch-2012-internaldet]
cited_by: [wang-2023-scc, fedorov-2023-detunionfind, liu-2024-kcore-batched]
```

**Problem and contract.** Static and incremental connectivity (and spanning forest) on multicores: sample, then finish while skipping the most frequent label.

**How it works.** Sampling by k-out (first edge + k−1 random), BFS or LDD; finish by union-find variants (UF-Rem-CAS, Async, Hooks, Early, JTB), Liu–Tarjan, SV or label propagation. Rem-CAS links the larger root under the smaller (Alg. 14), so roots are component minima.

**Results, with their conditions.** 4 × E7-8867 v4, 144 hyper-threads, loading not timed. com-Orkut (Table 3): UF-Rem-CAS without sampling 19.1 ms; with k-out 8.6 ms; LDD + Rem-CAS 8.5 ms; GAP Afforest on that machine 73.2 ms. Table 8: GatherEdges (one indirect read per edge) 16.5 ms, so sampled ConnectIt reads less than one indirect value per edge. k-out sampling: 1.4–3.9× over no sampling on low-diameter graphs. Hyperlink2012: 8.20 s. Our official same-machine run: ConnectIt 0.0190 s, GAP 0.0127, ours 0.0181 on orkut at 16 threads (R file) — GAP Afforest is the fastest here, unlike on the paper's 4-socket machine.

**Limits.** In RAM on one NUMA box; the semi-external variant is future work (§C.6); first-k sampling fails on lexicographically ordered web graphs; Rem splicing is not linearizable for mixed finds and unions.

**Takeaways for Everygraph.** Min-root linking gives canonical labels for free (D14 holds). Streamed: k-out needs two passes, no sampling one pass. Test: sampling phase alone vs GatherEdges on orkut on our machine; if WCC exceeds about 1.5× GatherEdges, the loss is in the finish phase.

**Safe claims and do-not-claim.** Safe: "ConnectIt-style k-out sampling + Rem-CAS union-find." Do not claim ConnectIt proves k-out bounds for k = 2 (Holm et al. need k = Ω(log n); a 2026 preprint claims k ≥ 2).

**Citation leads.** Holm et al. k-out; Jayanti–Tarjan concurrent union-find; "Two choices suffice" (arXiv 2610.42067); FastCC (TACO'26, missing).

**Decision proposed.** monitor (we follow it); experiment: a one-pass, no-sampling variant for the streamed source.

## dong-2021-rho-stepping

```yaml
title: Efficient Stepping Algorithms and Implementations for Parallel Shortest Paths
authors: Xiaojun Dong, Yan Gu, Yihan Sun, Yunming Zhang
year: 2021
venue: SPAA 2021
doi: 10.1145/3409964.3461782
arxiv: 2105.06145
record: crossref:10.1145/3409964.3461782
fulltext: https://arxiv.org/pdf/2105.06145v3
local: /home/tux/graphlab/papers/kernels/2021-dong-rho-stepping.pdf sha256:87e18463f90480230d54cf02e35285c4d11cb27dc11647e1612063279a8473d4
code: https://github.com/ucrparlay/Parallel-SSSP @ a160e5eaf5bed40e2c2626d6d46e526129b2f274 (MIT)
read: full
read_parts: [§1–7, App. B–H, Tables 2–4, Figs. 1–3, 7–15; §5 proofs skimmed; sssp.h:1–336, sssp.cc:119–142, graph.h:24–30] (delegated to the SSSP reader)
retrieved: 2026-11-30
area: r2-kernels
cites: [meyer-1998-delta-stepping, zhang-2020-ordered-graphit, nguyen-2013-galois]
cited_by: [dantonio-2026-mind-the-gap, dantonio-2025-adamw, wen-2025-practicalbfs, dantonio-2025-wasp]
```

**Problem and contract.** Exact SSSP, positive weights, through a lazy-batched priority queue (Update, Extract(θ)); algorithms differ in θ. Distances only.

**How it works.** Δ*-stepping: θ = iΔ, i advances every step (no bucket settling). ρ-stepping: θ = the ρ-th smallest frontier distance from 1000 samples. Sparse mode: hash bag + 2 flag arrays; dense mode: flags over n; switch at frontier < n/(m/n). Bidirectional relaxation on undirected graphs (pull then push). Local BFS up to 4096 vertices on super-sparse rounds. Defaults ρ = 2^20, Δ = 2^15 for u32 weights.

**Results, with their conditions.** 4 × Xeon Gold 6252, 192 hyper-threads, uniform integer weights [1, 2^18) on social/web graphs, original weights on roads, best Δ per competitor, 10 sources (Table 4): orkut Δ* 0.123 s, ρ-best 0.125, ρ fixed 2^21 0.132, GAP 0.240, Galois 0.194, Julienne 0.268. 1.3–2.6× over prior systems on social/web; RoadUSA Δ* 0.26, Galois 0.29, GAP 0.33. A Δ 2–4× off costs about 20%, 4–8× off about 50% (Figs. 1, 14); best Δ differs by up to 2^12× between systems on one graph.

**Limits.** ρ's robustness was tested only on uniform weights (dantonio-2026-mind-the-gap refutes it for natural weights); no parents; u32 distances; the threshold sample reads a frontier whose order depends on CAS timing (inference). Memory about 14 B per node (u32), 18 B with f64 (code).

**Takeaways for Everygraph.** Our SSSP is already Δ*-like. Cheap ideas: a sampled-quantile threshold mode (deterministic if sampled with a counter-based RNG over our sorted frontier), and bidirectional relaxation on symmetric graphs. Test: on orkut, our Δ* across a Δ sweep against the Parallel-SSSP binary with identical integer weights, recording visits per vertex.

**Safe claims and do-not-claim.** Safe: "ρ-stepping was reported 1.3–2.6× faster than GAP, Galois and Julienne on five social/web graphs at 96 cores with uniform integer weights." Do not claim ρ needs no tuning.

**Citation leads.** Radius stepping (SPAA'16); Meyer, Buckets strike back (IPDPS'02); parallel PPSP and batch queries (SPAA'25, arXiv 2506.16488).

**Decision proposed.** experiment: a quantile-threshold mode behind a flag, with a bit-identity test across modes.

## dong-2023-fastbcc

```yaml
title: Provably Fast and Space-Efficient Parallel Biconnectivity
authors: Xiaojun Dong, Letong Wang, Yan Gu, Yihan Sun
year: 2023
venue: PPoPP 2023
doi: 10.1145/3572848.3577483
arxiv: 2301.01356
record: arxiv:2301.01356
local: /home/tux/graphlab/papers/kernels/2023-dong-biconnectivity.pdf sha256:2e5bb5d984e6effc69c10fdbabea3d80fbc6266edda3c0524d9fa138aca0fb83
code: https://github.com/ucrparlay/FAST-BCC @ 921a6530ebd67dca04ac5d84958488608beb4674 (MIT); also PASGAL src/BCC
read: full
read_parts: [abstract, §1, §3.3–3.4, §4 with Alg. 1, §5, §6 with Table 2, App. C–D] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [dhulipala-2020-connectit, dhulipala-2018-gbbs]
cited_by: []
```

**Problem and contract.** Biconnected components of an undirected graph in O(n) extra space; a label per non-root vertex and a head per label.

**How it works.** (1) A spanning forest by connectivity (LDD + Jayanti–Tarjan union-find, hash bags, local search); (2) root it by an Euler tour (semisort, list ranking); (3) tags first, last, low, high, parent with a sparse-table RMQ; (4) connectivity on the implicit skeleton (G without fence tree edges and back edges); (5) heads from fence edges. O(n+m) expected work, polylog span.

**Results, with their conditions.** 4 × Xeon Gold 6252, 192 hyper-threads, median of 10, 27 graphs (Table 2): orkut 0.103 s vs GBBS 0.158, sequential Hopcroft–Tarjan 3.14; TW 1.44 vs 2.83; FT 3.10 vs 6.44; USA road 0.336 vs GBBS 4.64, sequential 2.25; HL12 89.1 vs 104. Geomean 3.1× over the best baseline per graph; 10× over GBBS on large-diameter graphs. Tarjan–Vishkin needs up to 11× more space (Fig. 7).

**Limits.** One 4-socket machine; labels depend on the forest (the partition does not).

**Takeaways for Everygraph.** The algorithm of record for a biconnectivity, articulation point and bridges kernel (portfolio rank 5). It reuses connectivity twice; new pieces: spanning-forest output from WCC, Euler tour with list ranking, sparse-table RMQ, a filtered second WCC. The partition is unique; canonicalize labels in a post-pass. Bridges from the tags of tree edges (inference). Oracle: sequential Hopcroft–Tarjan. Test: a bridges-only kernel on orkut and an OSM road vs sequential Hopcroft–Tarjan at 16 threads.

**Safe claims and do-not-claim.** Safe: "FAST-BCC: O(n) space, 3.1× geomean over the best baseline on 192 hyper-threads (PPoPP'23)." Do not claim its labels are canonical.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** adopt as the algorithm of record for the future kernel; schedule after WCC can output a spanning forest.

## dong-2023-semisort

```yaml
title: High-Performance and Flexible Parallel Algorithms for Semisort and Related Problems
authors: Xiaojun Dong, Yunshu Wu, Zhongqi Wang, Laxman Dhulipala, Yan Gu, Yihan Sun
year: 2023
venue: SPAA 2023
doi: 10.1145/3558481.3591071
arxiv: 2304.10078
record: openalex:W4366766697
fulltext: https://arxiv.org/pdf/2304.10078v1
local: /home/tux/graphlab/papers/r2-kernels/2023-dong-semisort.pdf sha256:8ac17c5f22d76ff0a233d9fa942a2ab326fd176aa2e86210b87dca8b7d723e2f
read: partial
read_parts: [§1–3, §3.5, §5 setup, collect-reduce and applications, Tables 4–5; proofs skimmed] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [blelloch-2020-parlaylib, dhulipala-2018-gbbs]
cited_by: []
```

**Problem and contract.** Semisort, histogram and collect-reduce for any key type.

**How it works.** Sample heavy keys; blocked distribution into fixed subarrays with a count matrix and a column-major prefix sum; light buckets recurse; collect-reduce combines heavy keys in place. Stable and race-free.

**Results, with their conditions.** 4 × Xeon Gold 6252, 192 hyper-threads: 10^9 64-bit records, 3.4× over GSSB and ≥ 1.35× over the best other method (Fig. 1); graph transpose on 4 graphs up to 2.04 B edges, fastest on 3 (Table 4).

**Limits.** Synthetic inputs dominate; O(n) extra space; the subarray size as a function of P is not stated.

**Takeaways for Everygraph.** The deterministic group-by of primitives.md § 2 item 4 (CDLP label counting, k-core histogram, transpose at ingest), if the blocking is fixed by n. Test: twitter transpose in our ingest vs a counting-sort transpose at 16 threads.

**Safe claims and do-not-claim.** Do not claim bit-stability for float collect-reduce across thread counts.

**Citation leads.** Parallel integer sort (PPoPP'24, 10.1145/3627535.3638483).

**Decision proposed.** monitor; experiment when CDLP is built.

## dong-2024-pasgal

```yaml
title: PASGAL: Parallel And Scalable Graph Algorithm Library
authors: Xiaojun Dong, Yan Gu, Yihan Sun, Letong Wang
year: 2024
venue: SPAA 2024 (brief announcement)
doi: 10.1145/3626183.3660258
arxiv: 2404.17101
record: openalex:W4396812314
fulltext: https://arxiv.org/abs/2404.17101v1
local: /home/tux/graphlab/sota-2026-11-26/papers/kernels/2404.17101.pdf sha256:73361eaa0c98ef75e41a1121ead60b659160355e90d5f37c3c1ea223027b7f80
code: https://github.com/ucrparlay/PASGAL, snapshot without .git at sota-2026-11-26/papers/kernels/code/ucrparlay_PASGAL (MIT); commit to pin
read: full
read_parts: [§1–4, App. Tables 2–5, Figs. 1–2; src/BFS/bfs.h:1–223, src/hashbag.h:1–152, src/graph.h:24–75] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [dhulipala-2018-gbbs, beamer-2015-gap, beamer-2012-dobfs, blelloch-2020-parlaylib]
cited_by: [wen-2025-practicalbfs]
```

**Problem and contract.** BFS, SCC, BCC and SSSP (k-core later) for large-diameter graphs, where O(D) synchronized rounds dominate.

**How it works.** Vertical granularity control: a task runs a local search of up to 128 nodes over several hops; frontiers in hash bags (geometric chains of open-addressing chunks); distances by `write_min` (a node may be visited more than once); frontier i holds distances in (2^(i−1), 2^i], 9 bags; the local queue switches off when the frontier grows more than 10×; sparse or dense by a sampled size estimate; dense mode pulls with early break.

**Results, with their conditions.** 4 × Xeon Gold 6252, 192 hyper-threads. BFS (Table 5), PASGAL / GBBS / GAP: orkut 0.012 / 0.007 / 0.011 s; twitter 0.136 / 0.077 / 0.116; road AF 0.05 / 0.7 / 0.2; NA 0.31 / 5.4 / 1.4. SCC on roads 1.40–3.34 s against GBBS 24.6–129 s (Table 4). SSSP results are not shown.

**Limits.** BFS returns distances, not parents (bfs.h:217). Up to 2× slower than the best baseline on social graphs. Memory: nine bags, each with a pool of at least 2n entries, so 85–160 B of BFS state per node (inference from bfs.h:41–44, hashbag.h:29–40). Bag order depends on CAS timing (the set is deterministic, the order is not).

**Takeaways for Everygraph.** VGC keeps BFS distances unique, so a VGC mode for high-diameter graphs fits D14 (our parents come from the distances). Under our budget it needs one shared bag or a bounded block pool. Our official orkut comparison with PASGAL (0.0247 s, distances) is a different contract from our BFS with parents. Test: an OSM road graph at 16 threads, ours vs GAP vs PASGAL, with peak RSS.

**Safe claims and do-not-claim.** Safe: "PASGAL's VGC BFS was 4–7× faster than GAP on OSM roads on 192 hyper-threads (Table 5)." Do not claim it computes parents or is low-memory.

**Citation leads.** Wang et al. SCC (SIGMOD'23); Dong et al. SPAA'21; Orionet PPSP (SPAA'25); Hyb-Stepping (FCPC'25).

**Decision proposed.** experiment: a bounded-memory VGC mode for high-diameter BFS and SSSP, chosen by a sampling rule.

## fedorov-2023-detunionfind

```yaml
title: Provably-Efficient and Internally-Deterministic Parallel Union-Find
authors: Alexander Fedorov, Diba Hashemi, Giorgi Nadiradze, Dan Alistarh
year: 2023
venue: SPAA 2023
doi: 10.1145/3558481.3591082
arxiv: 2304.09331
record: s2:6747408cbd247daf30fcf3df86e17cf16f3e8cb3
local: /home/tux/graphlab/papers/kernels/2023-fedorov-det-union-find.pdf sha256:d9edf9fc22c8d104957479887d61c681576a89a213443cc69d2eb6456cb45c68
read: partial
read_parts: [§1–2, §4, Listing 2, Thm 4.3, §6, App. B, Figs. 4–7; proofs skimmed] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [blelloch-2012-internaldet]
cited_by: []
```

**Problem and contract.** Not covered at this read depth.

**How it works.** Prefix windows with deterministic reservations (write_min of the edge index on the smaller root); commit up to the first failure; adaptive window size.

**Results, with their conditions.** Java on 4 × Xeon Gold 6150; figure-only (Figs. 4, 7); all methods drop beyond 64 threads.

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** Not needed for WCC labels (min-root suffices). Relevant only for a deterministic spanning forest or a Kruskal MST equal to the sequential one. Needs a random edge order: poor out-of-core fit.

**Safe claims and do-not-claim.** Not covered at this read depth.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** defer (spanning-forest feature only).

## fuad-2025-bfsblitz

```yaml
title: "BFSBlitz: A Highly Parallel Graph System for Breadth-First Search"
authors: Sakib Fuad, Ashkan Vedadi Gargary
year: 2025
venue: FCPC 2025 (FastCode Programming Challenge), 33–37
doi: 10.1145/3711708.3723444
record: crossref:10.1145/3711708.3723444
fulltext: owner download (ACM DL, CC BY 4.0), 2026-11-30
local: /home/tux/graphlab/papers/r2-kernels/2025-fuad-bfsblitz.pdf sha256:8e3852eab5faa48a68934649b3aae93b5cfbe480977dbb17c85439145a14dee5
read: full
read_parts: [§1–5, Algs. 1–5, Tables 1–2]
retrieved: 2026-11-30
area: r2-kernels
cites: [beamer-2012-dobfs, blelloch-2020-parlaylib]
cited_by: []
```

**Problem and contract.** BFS distances (no parents) on undirected graphs, shared memory.

**How it works.** Direction-optimizing BFS in ParlayLib: top-down with an atomic visited
array, per-thread next frontiers and frontier chunks sized by η/average degree;
bottom-up with a static vertex partition; a vector ↔ bitset frontier switch; graphs
with average degree < 10 run top-down only. VGC local queues were tried and lost
(Table 2).

**Results, with their conditions.** 24 cores (AWS c5d.12xlarge class), 96 GB; 8 contest
graphs. Geomean 1.90 G edges/s; 34.6× over serial BFS and 1.99× over its own best
top-down. No comparison with GAP, GBBS, PASGAL or Toggle Tree.

**Limits.** Distances only; self-relative baselines; parameters (η, α = 23, β = 30) tuned
on the evaluation graphs.

**Takeaways for Everygraph.** None. Nothing here beyond Beamer 2012 and GAP; no
reference to compare our BFS against.

**Safe claims and do-not-claim.** Do not cite as a frontier BFS.

**Citation leads.** The FCPC'25 BFS entries (chen-2025-fcpc-bfs).

**Decision proposed.** reject (not a frontier).

## gill-2020-optane

```yaml
title: Single Machine Graph Analytics on Massive Datasets Using Intel Optane DC Persistent Memory
authors: Gurbinder Gill, Roshan Dathathri, Loc Hoang, Ramesh Peri, Keshav Pingali
year: 2020
venue: PVLDB 13(8)
doi: PVLDB 13(8) DOI not verified (an earlier guess resolved to another work)
arxiv: 1904.07162
record: arxiv:1904.07162
local: /home/tux/graphlab/papers/kernels/2020-gill-optane-galois.pdf sha256:d79b72798bdb3ded5230729ff24f5e4ebc7320d22cbc1a543299e831c28c3e5f
read: partial
read_parts: [§1, §3 setup, Table 3, §4, §5 with Figs. 7–8 text, §6.1, §6.2] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [nguyen-2013-galois, beamer-2015-gap, dhulipala-2018-gbbs, zhang-2018-graphit]
cited_by: []
```

**Problem and contract.** Galois and other frameworks on Optane DC (memory mode and app-direct) for graphs up to 128.7 B edges.

**How it works.** Not covered at this read depth.

**Results, with their conditions.** 2 × Cascade Lake (48 cores / 96 threads), 384 GB DDR4 + 6 TB Optane. Graphs (Table 3): kron30, clueweb12, uk14 (diameter 2,498), wdc12 (3.56 B nodes, 128.7 B edges, diameter 5,274). **The framework comparison (Fig. 9: Galois 3.8× over GraphIt, 1.9× over GAP, 1.6× over GBBS on average) is on Optane memory mode at 96 threads; there is no DRAM-only framework comparison.** Fig. 10: Optane costs +7.3% over DRAM on average (up to +65%). Reasons given: asynchronous sparse worklists for SSSP and CC, label propagation with shortcutting for CC, push-only sparse BFS on high-diameter crawls, explicit 2 MB pages (TLB misses −1.9× to −11.2×), NUMA policy, allocating only the edge directions needed.

**Limits.** Optane-specific, mostly web crawls, best algorithm per input for Galois, 2020 baselines.

**Takeaways for Everygraph.** Never quote the 1.6–1.9× as a DRAM result (the earlier review's sota-kernels § 2 sentence needs this qualifier). Transferable to us: 2 MB pages for CSR and state arrays (A/B: THP always vs madvise, orkut and twitter BFS/PageRank at 16 threads); not materializing in-edges for push-only kernels.

**Safe claims and do-not-claim.** Safe: "On Optane memory mode at 96 threads Galois was on average 1.6× faster than GBBS and 1.9× faster than GAP (Fig. 9)." Do not drop "Optane" from that sentence.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** experiment: a huge-page A/B in the performance pass; no algorithm change.

## gleich-2004-parallel

```yaml
title: Fast Parallel PageRank: A Linear System Approach
authors: David Gleich, Leonid Zhukov, Pavel Berkhin
year: 2004
venue: Yahoo! Research technical report YRL-2004-038
record: none found by API (technical report)
fulltext: https://www.cs.purdue.edu/homes/dgleich/publications/gleich2004-parallel.pdf
local: /home/tux/graphlab/papers/r2-kernels/2004-gleich-parallel.pdf sha256:68dab5dea10f48ce9e6c2329b592aedd5e57fbbecd89ab6d91173d01d919cfe0
read: partial
read_parts: [§2–3, Table 3] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: []
```

**Problem and contract.** Not covered at this read depth.

**How it works.** Not covered at this read depth.

**Results, with their conditions.** Table 3, iterations to absolute residual 1e-7, PETSc on 20–140 processors: db (70 M nodes, 1 B edges) power 62, Jacobi 58, GMRES 29, BiCGSTAB 15 (each ≥ 2 products); av (1.4 B nodes, 6.6 B edges) power 72, BiCGSTAB 26. Wall time is not much better: av 2128 s power vs 1690 s BiCGSTAB. "Convergence of Krylov methods strongly depends on the graph and is non-monotonic."

**Limits.** 7–8 vectors; iterates can go negative; breakdown risk.

**Takeaways for Everygraph.** Krylov methods do not buy enough under a memory budget.

**Safe claims and do-not-claim.** Not covered at this read depth.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** defer.

## gleich-2010-innerouter

```yaml
title: An Inner-Outer Iteration for Computing PageRank
authors: David F. Gleich, Andrew P. Gray, Chen Greif, Tracy Lau
year: 2010
venue: SIAM J. Scientific Computing 32(1)
doi: 10.1137/080727397
record: crossref:10.1137/080727397
fulltext: https://www.cs.ubc.ca/~greif/Publications/gggl2010.pdf
local: /home/tux/graphlab/papers/r2-kernels/2010-gleich-innerouter.pdf sha256:9559edc84c2ef30978a9c5428659bcc21aff27b14612dcb1ca2e87313f03837f
read: partial
read_parts: [§3, §5, §6, Tables 6.1–6.4] (delegated; Tables 6.2 and 6.3 re-checked by the area author)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: []
```

**Problem and contract.** Accelerate the power method with an inner Richardson iteration on a smaller damping β < α; the same for Gauss–Seidel.

**How it works.** Outer splitting with β; inner iteration to tolerance η; switch to the power method when the inner loop converges in one step. A few extra vectors; deterministic.

**Results, with their conditions.** At α = 0.85, τ = 1e-7, wb-edu (9.8 M nodes, 57 M edges): 72 vs 74 matrix-vector products, marginal. Table 6.2 (α = 0.99, τ = 1e-7, MATLAB mex for the first five graphs): power method 1108 products on in-2004, 1096 on wb-edu, 896 on eu-2005. Table 6.3 (α = 0.99, τ = 1e-7, MATLAB mex): plain Gauss–Seidel 473 sweeps on in-2004, 450 on wb-edu, 439 on eu-2005, so Gauss–Seidel needs 43–59% fewer sweeps than the power method there. §5.2: Gauss–Seidel "often converges in roughly half the number of power method iterations" and "does not parallelize well".

**Limits.** Web graphs; α = 0.99 for the Gauss–Seidel numbers; sequential.

**Takeaways for Everygraph.** The best evidence found that in-order sweeps halve the iteration count. Our contract forbids schedule-dependent order, but a fixed-order sweep (sequential, or Gauss–Seidel inside fixed blocks with Jacobi between them) is deterministic, keeps the fixed point and keeps one sequential pull pass per iteration (out-of-core fit unchanged). No source measures the block form or α = 0.85 on large graphs.

**Safe claims and do-not-claim.** Safe: "At α = 0.99 and τ = 1e-7, Gauss–Seidel needed 43–59% fewer sweeps than the power method on five web graphs (Tables 6.2–6.3)." Do not claim: the same at 0.85, or for a parallel or blocked Gauss–Seidel.

**Citation leads.** Greif–Kurokawa 2011 (greif-2011-sor); Del Corso, Gullì, Romani 2005 (missing: bot wall); Arasu et al. 2002 (arasu-2002-pagerank).

**Decision proposed.** experiment: deterministic block Gauss–Seidel (P3 in synthesis.md).

## gleich-2015-beyondweb

```yaml
title: PageRank Beyond the Web
authors: David F. Gleich
year: 2015
venue: SIAM Review 57(3)
doi: 10.1137/140976649
arxiv: 1407.5107
record: crossref:10.1137/140976649
fulltext: https://arxiv.org/abs/1407.5107
local: /home/tux/graphlab/papers/r2-kernels/2015-gleich-beyondweb.pdf sha256:a93501d8c138f2ee93a79a28340b29e855d841ed5a031a3d73c5804608d53257
read: partial
read_parts: [§2 theorems, §6] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: []
```

**Problem and contract.** A survey of PageRank's uses and of its computation.

**How it works.** Thm 2.2: from x0 = 0, the Jacobi iterates are monotone and the L1 error is exactly α^k (exact arithmetic); from x0 = v it is at most 2α^k. Aside 2.3: the error is at most ‖r‖₁/(1−α). Thm 2.5: the normalized pseudo-PageRank equals PageRank when dangling mass goes to v, which is our contract S1.

**Results, with their conditions.** Section 6: "simple iterations suffice" for graphs under 100 M vertices.

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** Our L1-change stopping rule can be stated as a bound on the true error (about α/(1−α)·‖Δ‖₁ = 5.67·‖Δ‖₁ at 0.85; inference from Aside 2.3). Documentation only; it saves no iteration.

**Safe claims and do-not-claim.** Safe: the error bounds as stated in §2.

**Citation leads.** Langville–Meyer, "Deeper Inside PageRank".

**Decision proposed.** adopt, as a statement of stopping semantics in docs/spec.

## golub-2006-arnoldi

```yaml
title: An Arnoldi-type Algorithm for Computing PageRank
authors: Gene H. Golub, Chen Greif
year: 2006
venue: BIT Numerical Mathematics 46(4)
doi: 10.1007/s10543-006-0091-y
record: crossref:10.1007/s10543-006-0091-y
fulltext: https://www.cs.ubc.ca/~greif/Publications/gg_BIT.pdf
local: /home/tux/graphlab/papers/r2-kernels/2006-golub-arnoldi.pdf sha256:34354c7442d482bb7f43a8b0d4ad34e1ea06aa1be5f6ff42e89434d837713fa6
read: partial
read_parts: [§4, Tables 4.1–4.3] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: []
```

**Problem and contract.** Not covered at this read depth.

**How it works.** Restarted Arnoldi with k steps and a refined Ritz vector from a small SVD.

**Results, with their conditions.** L1 residual < 1e-7. Table 4.2 (Stanford, 282 k nodes), c = 0.85: power 77 products, k = 8: 64. Table 4.3 (edu, 2.0 M nodes), c = 0.85: power 84, k = 8: 64 (−24%). At 0.99: 2–3.3×. The text says at 0.85 "there is no improvement over the power method", stricter than its own k = 8 numbers.

**Limits.** k+1 vectors of n (9 at k = 8: 72 GB at n = 1e9 in f64); orthogonalization cost.

**Takeaways for Everygraph.** −17 to −24% of edge passes at 0.85 for 9× the vector memory: a poor trade under a budget.

**Safe claims and do-not-claim.** Not covered at this read depth.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** defer.

## greif-2011-sor

```yaml
title: A Note on the Convergence of SOR for the PageRank Problem
authors: Chen Greif, David Kurokawa
year: 2011
venue: SIAM J. Scientific Computing 33(6)
doi: 10.1137/110823523
record: crossref:10.1137/110823523
local: /home/tux/graphlab/papers/r2-kernels/2011-greif-sor.pdf sha256:c76416ad3e2c157f7822f783c5c5b261a6ff71857f4812039742ddc5fb588c90
read: abstract
read_parts: [abstract, line 14 checked by the area author]
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: []
```

**Problem and contract.** Not covered at this read depth.

**How it works.** Not covered at this read depth.

**Results, with their conditions.** Gauss–Seidel improves on Jacobi "by a factor of approximately two"; SOR gives no meaningful gain and diverges outside a narrow ω interval.

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** Do not try SOR.

**Safe claims and do-not-claim.** Not covered at this read depth.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** reject SOR; supports the Gauss–Seidel experiment.

## grimes-2026-qpid

```yaml
title: "Brief Announcement: QPID: A Scalable, Strict Concurrent Priority Queue"
authors: Olivia Grimes, Matthew Rodriguez, Ahmed Hassan, Michael Spear, Roberto Palmieri
year: 2026
venue: SPAA 2026 (brief announcement), 474–477
doi: 10.1145/3816782.3819208
record: crossref:10.1145/3816782.3819208
fulltext: owner download (ACM DL, CC BY 4.0), 2026-11-30
local: /home/tux/graphlab/papers/r2-kernels/2026-grimes-qpid.pdf sha256:936eb9b49fcd4911bf192c8528cf3a18067beb7d5e9788af8b80fb8b87420344
read: full
read_parts: [§1–5, Figs. 1–2]
retrieved: 2026-11-30
area: r2-kernels
cites: [zhang-2024-mbq, postnikova-2022-smq, rihani-2015-multiqueues]
cited_by: []
```

**Problem and contract.** A strict (linearizable extract-min) concurrent priority queue
for workloads with few distinct priorities and mostly low-priority inserts.

**How it works.** A skip list of distinct priorities plus a hash table from priority to
a multi-bag of job chunks, all under a software transactional memory. Inserts and
extract-min usually touch only the bag (constant expected time).

**Results, with their conditions.** 2 × Xeon Platinum 8160 (96 hardware threads),
LiveJournal only, BFS and PageRank with delta relaxation, MBQ's code base. BFS: over 35×
faster than the Lindén–Jonsson strict queue, close to the relaxed MBQ and SMQ. PageRank:
only QPID and MBQ finished in reasonable time.

**Limits.** Brief announcement; one graph; results as plots only.

**Takeaways for Everygraph.** None. Our kernels are bulk-synchronous with deterministic
buckets; a concurrent scheduler queue of any kind makes the schedule, and with it
float results and tie-breaks, depend on timing. Strictness of the queue does not fix
that.

**Safe claims and do-not-claim.** Do not cite for deterministic scheduling.

**Citation leads.** PIPQ (DISC'25); the full version.

**Decision proposed.** reject (scheduler model we do not use).

## grossman-2018-grazelle

```yaml
title: Making Pull-Based Graph Processing Performant
authors: Samuel Grossman, Heiner Litz, Christos Kozyrakis
year: 2018
venue: PPoPP 2018
doi: 10.1145/3178487.3178506
record: crossref:10.1145/3178487.3178506
fulltext: https://people.ucsc.edu/~hlitz/papers/grazelle.pdf
local: /home/tux/graphlab/papers/r2-kernels/2018-grossman-grazelle.pdf sha256:cf7c9b3f232cac3cf8d87ec3b9d7dccc4e444ccb0abb56ce4213f95fdc98483e
code: https://github.com/stanford-mast/Grazelle-PPoPP18 @ 5c95c1d498a3935a6e40202c34d5f32653132c1c (BSD-3-style, Stanford)
read: full
read_parts: [§1–7, Figs. 5–11; code source/phase_edge_pull_pr.asm 1–307, execution_pr.c, main.c 75–91, phases.c 41–67, graphdata.c 990–1060] (delegated to the locality reader)
retrieved: 2026-11-30
area: r2-kernels
cites: [shun-2013-ligra]
cited_by: [zhang-2018-graphit, lakhotia-2020-gpop]
```

**Problem and contract.** Pull PageRank (f64) with a parallel inner loop, no atomics, AVX2.

**How it works.** (a) Scheduler-aware pull: the edge array is cut into fixed units of 4-edge vectors; a unit keeps a running sum, stores it when the destination changes, and writes (last destination, partial sum) to a 32 B merge record at its end; one thread merges the records in unit order (phases.c 41–67). (b) Vector-Sparse format: 64-bit edges (48-bit neighbour, a valid bit, 15 bits of the destination), lists padded to multiples of 4 (8 B per edge plus padding); gathers on the rank array, prefetch only on the edge stream.

**Results, with their conditions.** 4-socket Xeon E7-4850 v3 (56 cores, 112 threads, 1 TB). Friendster with 65.6 M vertices and 1.81 B edges (half our adjacency count). Fig. 11 (log plot, read off): about 2 s per iteration on one socket, 0.7 s on four. Up to 15.2× over Ligra's pull (uk-2007); vectorization about 2× on the edge phase (Fig. 10a); scheduler awareness up to 50× over an atomic inner loop (a weak baseline). No GAP or Galois baseline. GraphIt Table 7 measured Grazelle at 54.36 s for 20 iterations on SNAP Friendster (2 × 12 Haswell).

**Limits.** 64-bit ids and twice CSR's bytes per edge; numbers read off a log plot.

**Takeaways for Everygraph.** The format does not fit a compressed sequential stream. The merge record is a deterministic way to split one long in-list (a hub) across threads if unit boundaries are fixed by data and merged in unit order; it matters only if hub splitting becomes a problem (S3 of sota-review-2026-11).

**Safe claims and do-not-claim.** Safe: "Grazelle's pull without atomics was up to 15.2× faster than Ligra's pull on uk-2007 (4 sockets)." Do not claim it beats GAP or GraphIt: neither was a baseline, and GraphIt measured it slower on Friendster.

**Citation leads.** Wedge (arXiv 1903.07754, frontier optimization, same group); Polymer; GraphMat.

**Decision proposed.** reject the format; monitor the merge record for hub splitting.

## hassan-2024-pd3

```yaml
title: An Efficient Multi-Core Parallel Implementation of SSSP Algorithm with Decreasing Delta-Stepping
authors: Rakibul Hassan, Shaikh Arifuzzaman
year: 2024
venue: IEEE HPEC 2024
doi: 10.1109/HPEC62836.2024.10938422
record: crossref:10.1109/HPEC62836.2024.10938422
fulltext: https://arifuzzaman.faculty.unlv.edu/paper/HPEC24_sssp.pdf
local: /home/tux/graphlab/papers/r2-kernels/2024-hassan-pd3.pdf sha256:e7b9ce2163f5a9837fb9b6d23fa1e3fcbe7859cea05030624e4f5e5b96ab905d
read: full
read_parts: [§I–V, Algs. 1–2, Tables I–II, Figs. 4–10] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [zhang-2020-ordered-graphit, meyer-1998-delta-stepping]
cited_by: []
```

**Problem and contract.** Not covered at this read depth.

**How it works.** Δ starts at 3× and shrinks by 1.2 per bucket; fusion; degree relabelling; adjacency sorted by weight.

**Results, with their conditions.** i7-13700 desktop, weights [1, 1000], Table II (ms) GAP / PD3: orkut 230 / 223, LJ 165 / 124, Twitter 2117 / 1749, Road-USA 545 / 547.

**Limits.** Unclear whether preprocessing is timed; one setup; no variance.

**Takeaways for Everygraph.** Only the weight-sorted adjacency idea is worth queueing.

**Safe claims and do-not-claim.** Not covered at this read depth.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** reject as a baseline claim; a negative-result-style data point (no gain on orkut and roads).

## hespanha-2017-asyncgs

```yaml
title: Asynchronous Gauss–Seidel for PageRank on a simulated network (title as in the PDF; year inferred)
authors: Daniel Silvestre, João Hespanha, Carlos Silvestre
year: 2017 (inferred)
venue: not resolved
record: not resolved by API
local: /home/tux/graphlab/papers/r2-kernels/2017-hespanha-asyncgs.pdf sha256:00889c01b115b8f68517cfe29a4c437100572a42304144d546bd07150e8ffdd9
read: abstract
read_parts: [skim] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: []
```

**Problem and contract.** Not covered at this read depth.

**How it works.** Not covered at this read depth.

**Results, with their conditions.** Gauss–Seidel 15 vs power 45 iterations on a small simulated network: weak evidence.

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** Not covered at this read depth.

**Safe claims and do-not-claim.** Not covered at this read depth.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** marginal; no decision.

## hu-2013-mgt

```yaml
title: Massive Graph Triangulation
authors: Xiaocheng Hu, Yufei Tao, Chin-Wan Chung
year: 2013
venue: SIGMOD 2013
doi: 10.1145/2463676.2463704
record: crossref:10.1145/2463676.2463704
fulltext: http://islab.kaist.ac.kr/chungcw/InterConfPapers/sigmod13-triangle.pdf (author lab copy)
local: /home/tux/graphlab/papers/r2-kernels/2013-hu-mgt.pdf sha256:7ced2ad5062dcecbbbeaa297de534fc7731e7ba880c5330f1b80b8803139dbcb
read: full
read_parts: [§1–7, Algs. 1–3, Theorems 1–2, Tables 1–2, Figs. 8–9 (plots only)] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: [shun-2015-triangles]
```

**Problem and contract.** Exact triangle listing in external memory with no assumption on the graph: O(E²/(MB) + K/B) I/Os, worst-case optimal for M ≥ |V|.

**How it works.** Orient by (degree, id); each iteration loads about cM out-edges (whole lists) into RAM; scan every N⁺(u); a triangle is reported in the iteration that holds its pivot edge; high-degree nodes pre-peeled.

**Results, with their conditions.** Single thread, 8 GB, HDD; graphs up to 1.34 B edges at M = 1 GB; MGT beat EM-CF, EM-NI, DGP and RGP by more than 10× in I/O and time in most cases (Fig. 8, plots only).

**Limits.** Sequential, HDD era, plots only.

**Takeaways for Everygraph.** #51's bounded-memory path maps onto the in-RAM kernel: chunks are contiguous id ranges of the oriented CSR that fit the budget; stream every N⁺(u) and merge with N⁺(v) for v in the chunk; Θ(m/M) passes; integer counts order-free (inference). Friendster: |E⁺| ≈ 1.8 B (about 7.2 GB at u32), so 4–5 passes at a 2 GB budget (arithmetic). Test: same count at 8 and 2 GB.

**Safe claims and do-not-claim.** Safe: the I/O bound as stated. Do not quote speed-ups as times.

**Citation leads.** Hu, Qiao, Tao TODS 2014 (counting); PDTL (2015).

**Decision proposed.** adopt as #51's out-of-core algorithm, as a chunked forward merge.

## hu-2025-fcpc-sssp

```yaml
title: Adaptive Optimizations for Parallel Single-Source Shortest Paths
authors: Runbang Hu, Chaoqun Li, Xiaojiang Du, Yuede Ji
year: 2025
venue: FCPC'25 (1st FastCode Programming Challenge, PPoPP), pp. 53–56
doi: 10.1145/3711708.3723450
record: crossref:10.1145/3711708.3723450
fulltext: ACM, supplied in /home/tux/graphlab/papers/found/ (found.tsv)
local: /home/tux/graphlab/papers/r2-kernels/2025-hu-fcpc-sssp.pdf sha256:e61583cc178bfeb58c51aba7d6157d4c6ba0ba3dd06a08cff986e3bf51427707
code: none
read: full
read_parts: [§1–5, Tables 1–2, Figs. 1–3]
retrieved: 2026-11-30
area: r2-kernels
cites: [meyer-1998-delta-stepping]
cited_by: []
```

**Problem and contract.** Δ-stepping SSSP with a graph-dependent Δ and bucket fusion.

**How it works.** Each adjacency list is sorted by weight, with one extra offset per node
for the light/heavy split; bucket fusion re-relaxes the current bucket locally under a
size threshold; Δ is chosen by graph class (dense small-diameter vs sparse large-diameter).

**Results, with their conditions.** Speedcode, 48 threads, 96 GB. Against serial Dijkstra
only (Table 2): 7.1× mean; slower than serial Dijkstra on three of 11 graphs (collab
network 0.18×, social network 0.40×, kNN 0.21×). Weight-sorted lists: 1.4× mean (Fig. 1).

**Limits.** Serial baseline only; slower than one thread on three graphs; Δ rule needs a
hand-tuned constant.

**Takeaways for Everygraph.** Confirms T9's point that Δ choice is fragile on real
weights. Sorting each list by weight would break our id-sorted lists (a derived layout
only). No decision changes. Where: P7 background.

**Safe claims and do-not-claim.** Safe: "an adaptive Δ-stepping was slower than serial
Dijkstra on three of eleven FCPC'25 graphs." Do not claim: a speed-up over GAP or Wasp.

**Citation leads.** None new.

**Decision proposed.** reject (weak baseline; no new technique for us).

## inariba-2017-rrb

```yaml
title: Random-Radius Ball Method for Estimating Closeness Centrality
authors: Wataru Inariba, Takuya Akiba, Yuichi Yoshida
year: 2017
venue: AAAI 2017, 125–131
doi: 10.1609/aaai.v31i1.10498
record: crossref:10.1609/aaai.v31i1.10498
fulltext: owner download (AAAI OJS), 2026-11-30
local: /home/tux/graphlab/papers/r2-kernels/2017-inariba-rrb.pdf sha256:80e7b02df865aaec52f91c8f28e857e42f9db93100b76934382f3c1b5a27ce47
read: full
read_parts: [all sections, Algs. 1–2, Theorems 1–11 (proof of 11 omitted by the authors), Tables 1–3, Figs. 1–2]
retrieved: 2026-11-30
area: r2-kernels
cites: [boldi-2013-hyperball, cohen-2014-ads-hip]
cited_by: []
```

**Problem and contract.** Estimate, for every vertex v, the generalized closeness
C_α(v) = Σ_{u≠v} α(d(u, v)) for a decreasing α; α(x) = 1/x is harmonic centrality.
Unweighted graphs, directed or not. The estimate is **unbiased** with a **proven
per-vertex error bound**.

**How it works.** Alg. 1 (RRB): each vertex u draws a rank r_u uniform in [0, 1]; a BFS
from u to depth τ = α⁻¹(r_u / t) increments an integer counter c(v) at every vertex it
visits; the estimate is c(v)/t. So u is counted at v with probability t·α(d(u, v)). For
harmonic centrality τ = ⌊t / r_u⌋: most BFSs are tiny, a few reach the whole graph.
Alg. 2 (RRB-BS) picks t without knowing C: start at t₀ = α(1)·k*/n, double t and
rerun until k̂ = Σc/n ≥ k* + s√k*. The "permutation rank" variant draws ranks as a random
permutation of (2i−1)/2n (better in practice, no proof). Space: one counter per vertex
(O(n log n) bits) plus BFS state.

**Results, with their conditions.**
- Theory: unbiased (Prop. 3); σ(Ĉ(v)) ≤ √(C(v)/t) (Thm. 4); for vertices at or above the
  average centrality, relative RMSE ≤ 1/√k* with probability ≥ 1 − 4/k* − 1/s² over the
  bootstrap (Thm. 9); expected time O(K·k*·m) when max C ≤ K·average C (Cor. 2, Thm. 10);
  the proportional-to-α sampling is optimal among β-RRB methods (Thm. 11, proof omitted).
- Experiments: 2 × Xeon E5540 (2009), **single thread**, C++ for RRB and ADS, the
  authors' **Java WebGraph** HyperBall. Harmonic centrality. Fig. 1: RRB-BS beats
  HyperBall and ADS in RMSE against time on the four smallest graphs (Wiki-Vote to
  web-NotreDame, ≤ 1.5 M edges); "about 20× faster at the same accuracy" on email-Enron.
  Table 3 (k* = 100, permutation ranks): enwiki-2013 (4.2 M nodes, 101 M edges) 224 s,
  soc-LiveJournal1 278 s; mean normalized RMSE over above-average vertices 1.7–5.8% on 12
  graphs, all under the 10% bound. Fig. 2: the measured RMSE lies on the Thm. 4 curve.

**Limits.** Authors: unweighted only in the analysis. Ours:
- **"Unbiased (as opposed to HyperBall)" is an assertion, not a measurement.** The paper
  gives no figure or number for HyperBall's bias; it compares RMSE (bias and variance
  together) averaged over all vertices.
- The comparison with HyperBall uses only graphs up to 1.5 M edges, one thread, and Java
  against C++.
- Each BFS is random access; there is no streamed form. Cost grows with the centrality of
  high-degree vertices (the factor K), which is larger on skewed graphs.
- A parallel form (many small BFSs at once) needs per-thread visited state; the paper has
  none.

**Takeaways for Everygraph.**
- **For #52 (m3-09) this is a better default than HyperBall for harmonic and closeness
  in RAM.** It prints a true guarantee where #52 today must print "no proven bound":
  relative RMSE ≤ 1/√k* for vertices at or above the average, with the stated
  probability. That fits the approximate-results contract directly (guarantee kind,
  k*, s, seed).
- **Bit identity is structural.** Counters are integers and each BFS adds 1 to each
  visited vertex, so the sum does not depend on thread order or chunking. Ranks come
  from the counter RNG keyed by (seed, u) (m2-27); τ = ⌊t/r_u⌋ is one IEEE division,
  correctly rounded on every platform, so no libm. The bootstrap's stop test is
  data-defined. None of HyperBall's four determinism rules is needed.
- **HyperBall stays** for the neighbourhood function, reachable-set sizes, diameter
  estimates and the streamed regime (one sequential pass per hop); RRB cannot stream.
- Costs and risks: about 100–300 edge passes of random-access BFS at k* = 100 (estimate
  from Thm. 1 and the K factor), against HyperBall's diameter-many passes with
  register merges. Per-thread visited sets cost n bits per thread for the few large
  BFSs; small balls fit in a small hash set. No code licence (paper only).
- Cheapest falsifiable test (part of #52's experiment): on soc-Slashdot0902,
  web-NotreDame and com-dblp, compute exact harmonic centrality, then 100 seeds each of
  HyperBall (m = 64) and RRB-BS (k* = 100) at 16 threads. Measure HyperBall's mean
  signed error per vertex (its bias, which nobody has published) and both methods'
  RMSE at equal time. Keep RRB as default if its RMSE at equal time is not worse.

**Safe claims and do-not-claim.** Safe: "RRB's harmonic-centrality estimate is unbiased
and its relative RMSE for above-average vertices is at most 1/√k* (Inariba et al. 2017,
Prop. 3, Thm. 9)." Do not claim "HyperBall is biased" on this source's authority, nor
"RRB is 20× faster than HyperBall" beyond email-Enron on one thread.

**Citation leads.** Akiba–Yano, compact ADS (KDD'16); Cohen 2015 HIP; Chechik, Cohen,
Kaplan, closeness with sampling (APPROX'15); Bergamini et al., top-k closeness; forward
citers of RRB (Semantic Scholar) for parallel versions.

**Decision proposed.** experiment, then adopt for #52 as the in-RAM default for harmonic
and closeness, with HyperBall kept for the other outputs and the streamed regime.

## jamet-2024-sdc

```yaml
title: Practically Tackling Memory Bottlenecks of Graph-Processing Workloads
authors: Alexandre Valentin Jamet, Georgios Vavouliotis, Daniel A. Jiménez, Lluc Alvarez, Marc Casas
year: 2024
venue: IPDPS 2024, 1034–1045
doi: 10.1109/IPDPS57955.2024.00096
record: crossref:10.1109/IPDPS57955.2024.00096
fulltext: owner download (IEEE Xplore), 2026-11-30; slides from Zenodo 10.5281/zenodo.11398317 (CC-BY)
local: /home/tux/graphlab/papers/r2-kernels/2024-jamet-sdc.pdf sha256:45b14c14aae29d4e94c7e77871448e86a4b4f8cfd59f7eacf2cb8912beca97da; slides /home/tux/graphlab/papers/r2-kernels/2024-jamet-sdc-slides.pdf sha256:57b31dcd795723d0bee6694741dc3867159c39308e4f5af0273e9c83eec5090b
read: full
read_parts: [§I–V, Algorithm 1, Tables I–IV, Figs. 1–14; §VI related work skimmed]
retrieved: 2026-11-30
area: r2-kernels
cites: [beamer-2015-gap, balaji-2021-popt]
cited_by: []
```

**Problem and contract.** A hardware change: a PC-indexed stride predictor (LP, 32
entries) sends loads with large strides to a small Side Data Cache (SDC, 8 KB, 1 cycle)
next to L1D, bypassing L2 and LLC, with a directory extension for coherence. About
10 KB per core.

**How it works.** LP keeps per PC the last block address and a shifted sum of strides;
above a global threshold (τ = 8 blocks) the load goes to the SDC; a miss there fills
from DRAM into the SDC only, so irregular data does not pollute L1D, L2 and LLC.

**Results, with their conditions.** ChampSim simulation of a Cascade Lake-like core
(Table I); the six GAP kernels on six graphs (36 workloads), SimPoints of 200 M
instructions, single thread; 50 random 4-thread mixes of independent single-thread
workloads. Baseline: 78.6% of L1D misses also miss L2 and LLC (Fig. 2). SDC+LP: 20.3%
geomean speed-up single-core, 20.2% on the mixes; T-OPT 9.4%, doubling the LLC 11.2%; an
"expert programmer" who routes data structures by hand gets 19.1% (Fig. 13).

**Limits.** Simulation only; no multi-threaded single workload (the 4-core mixes are
independent programs); needs new hardware.

**Takeaways for Everygraph.** No software lever. One fact supports P0's prior: in the
GAP kernels on large graphs, L2 and LLC serve almost none of the irregular loads, so the
cost per random access is a DRAM latency. A software analogue (non-temporal or
streaming hints on the random-access array) is not proposed and is not supported by
this paper.

**Safe claims and do-not-claim.** Safe: "In simulation, 78.6% of L1D misses of the GAP
kernels also missed L2 and LLC (Jamet et al. 2024, Fig. 2)." Do not cite it as a
measurement on real hardware.

**Citation leads.** T-OPT/P-OPT (balaji-2021-popt); DROPLET; IMP prefetcher.

**Decision proposed.** reject (hardware).

## jamshidi-2020-peregrine

```yaml
title: Peregrine: A Pattern-Aware Graph Mining System
authors: Kasra Jamshidi, Rakesh Mahadasa, Keval Vora
year: 2020
venue: EuroSys 2020
doi: 10.1145/3342195.3387548
arxiv: 2004.02369
record: crossref:10.1145/3342195.3387548
local: /home/tux/graphlab/papers/r2-kernels/2020-jamshidi-peregrine.pdf sha256:fa45bdbc4a2ca802c2bb48736248b32dfb15abe08cd149548921f2186418e62b
code: https://github.com/pdclab/peregrine @ 0f68f0574280af165951ccda091a33dc6fad1333 (GPL-3.0)
read: full
read_parts: [§1–7, Tables 1–6, Figs. 1, 4–13; core/DataGraph.cc:20–104, core/Peregrine.hh:60–200] (delegated to a helper)
retrieved: 2026-11-30
area: r2-kernels
cites: [shun-2015-triangles]
cited_by: []
```

**Problem and contract.** Not covered at this read depth.

**How it works.** Pattern-aware DFS mining with symmetry breaking, vertex-cover core matching, completion by intersection or difference; graph in RAM.

**Results, with their conditions.** 8 cores: triangles orkut 13.75 s, Friendster 296.99 s. Sandslash Table 5 (56 threads): Peregrine orkut 7.3 s vs GAP 2.7 s.

**Limits.** A u32 adjacency cursor (DataGraph.cc:96) breaks above about 4.29 G entries (reading); early-stop results schedule-dependent.

**Takeaways for Everygraph.** Not a triangle baseline; pattern mining out of scope; GPL-3.0, ideas only.

**Safe claims and do-not-claim.** Not covered at this read depth.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** monitor.

## jia-2026-fastcc

```yaml
title: "FastCC: A System-Algorithm Co-Design for Connected Components Computation on Large Power-Law Graphs"
authors: Menghan Jia, Yongquan Fu, Yiming Zhang, Xinhai Chen, Dongsheng Li
year: 2026
venue: ACM TACO 23(2), art. 48 (June 2026), 25 pages
doi: 10.1145/3803020
record: crossref:10.1145/3803020
fulltext: owner download (ACM DL, CC BY-NC-ND 4.0), 2026-11-30
local: /home/tux/graphlab/papers/r2-kernels/2026-jia-fastcc.pdf sha256:e21bf04d3b359af7cfe4885ae46dab38e9c947d6f5ea939dc42d4402cf2b54a2
code: https://doi.org/10.5281/zenodo.16890804 (not read)
read: full
read_parts: [§1–7, Algs. 1–4, Tables 1–8, Figs. 1–8; references skimmed]
retrieved: 2026-11-30
area: r2-kernels
cites: [dhulipala-2020-connectit, sutton-2018-afforest, beamer-2015-gap]
cited_by: []
```

**Problem and contract.** Connected components (WCC on the undirected view) on
power-law graphs in shared memory. Output: a label per vertex; the root's component gets
the root's id, the rest get ConnectIt's union-find labels. No canonical labelling.

**How it works.** BFS sampling with a fixed plan (§3–4):
- The root is the highest-degree vertex, found during CSR construction (§3.1).
- One push step only: the root's adjacency list is split by edge index over the
  workers, and each worker writes `label = root` to its slice of neighbours, without
  checks or atomics (Alg. 1).
- Then pull only: each worker owns a fixed vertex range and keeps a private frontier of
  its unlabelled, non-isolated vertices (Alg. 2). A pull round scans each frontier vertex's
  list and stops at the first neighbour labelled `root` (early exit). Labels written in
  this round are visible at once ("relaxed synchronization", Alg. 3), so a label can
  travel several hops in one round. The frontier is compacted in place. One barrier per
  round.
- Completion: ConnectIt's union-find, unchanged, on the vertices still unlabelled
  (Alg. 4, §3.1).
- Workers are MPI processes over shared memory (shmget), one single-threaded process
  per core (§3.2, §5.1).

Alg. 4 as printed loops `while q1 > 0`. A vertex outside the root's component never
finds a root-labelled neighbour, so it stays in the frontier and the loop would not end.
The code must stop when the frontier stops shrinking; the paper does not say so.

**Results, with their conditions.** 2 × Xeon MAX 9462 (64 cores), HBM2e in cache mode,
512 GB, `numactl -i all`, mean of 5 runs, "algorithm-execution time" (load and CSR
build excluded). Second machine: 2 × Xeon Platinum 8558P (96 cores, DDR5), four graphs.
- **The headline "10.6–55.5× (average 37.8×) over ConnectIt and vGraph" is the mean, per
  graph, of FastCC's speed-up over all 12 baselines in Table 3**, slow non-sampling ones
  included (SV, LP, LTJ, JYT, BFSCC, ECL-CC). Recomputed from Table 3: TW 56.1×,
  UK 10.5×, K27 55.4×, which matches the stated range. The conclusion (§7) states a
  different range, 4.97–38.6× (average 23.1×).
- **Against the best baseline per graph (Table 3, 9462):** IC 1.60×, TW 3.06×, HP 2.28×,
  UK 1.28× (all over GAP's Afforest, "UF-neighbor"); K25–K29 1.62–2.38× (over vGraph).
  Clueweb12 (42.6 G edges): 19.2× over vGraph, the only baseline that did not run out of
  memory.
- **Against ConnectIt's best sampling variant:** 1.54× (UK) to 7.17× (K27).
- **Without HBM (Table 5, 8558P, computation time):** over GAP Afforest TW 3.3×
  (0.024 vs 0.080 s), UK 1.3× (0.186 vs 0.241), Kron26 3.5×, Kron27 3.3×.
- Peak memory (Table 6, whole run with CSR build): TW 25.2 GB vs ConnectIt 82.8 and
  GAP 44.6; the gain is mostly in preprocessing (streamed chunk build, as vGraph).
- Ablations (Figs. 6–8, Table 8): a random root varies TW from 0.050 to 0.203 s; the
  fixed root without edge splitting is 76% slower than a random root on Kron26; relaxed
  synchronization cuts the remaining pull time on TW from 0.091 to 0.034 s. After the
  first push, pull with early exit reads 72% of the edges push would on TW and 3.5% on
  Kron26; on UK it reads 74× more (load ratio 0.013), yet one push step still wins
  overall because relaxed rounds label 57% of the remaining vertices in the second round.
- Not compared: GBBS, Galois, Ligra; any run at 16 threads; Friendster.

**Limits.** Authors: designed for power-law graphs with a giant component reachable from
the top hub; road graphs and graphs with many mid-size components are not evaluated.
Ours: the main results run on HBM; every baseline is in its default configuration on the
authors' machine; the sampling phase depends on the giant component containing the
maximum-degree vertex; the "relaxed" pull reads other workers' labels without
synchronization (benign in C here, a data race by the letter of the C++ model).

**Takeaways for Everygraph.**
- **The WCC frontier has moved, but by about 1.3–3.5×, not 10–55×.** Against GAP's
  Afforest on its own machine FastCC is 1.3–3.5× faster at 64–96 cores. Our WCC is
  1.43× slower than GAP's Afforest on orkut at 16 threads (synthesis § 2). If the ratio
  holds at 16 threads, the gap to FastCC is about 2–5× on social graphs. Where: m3-05
  (components), P5 (same-machine references). Condition: power-law graphs with one
  giant component.
- **The design keeps our answer unique.** The set reached from the root is the root's
  component for any schedule, so the relaxed pull (a chaotic, Gauss–Seidel-like sweep)
  and the edge-split first step change only the time. Labels are made canonical
  afterwards (minimum id per component), as for every WCC strategy we have (T8). Rust
  needs relaxed atomic loads and stores for the label array (almost free, T14).
- **Parts that transfer:** the root from the stored degrees (free in `.eg`); one
  edge-split push from the hub; per-worker vertex ranges with private, in-place
  compacted frontiers; pull with early exit and in-round visibility; union-find only on
  what is left. Cost: a second WCC strategy under the existing contract, about 300
  lines in the lab. Risk: graphs where the max-degree vertex is not in the giant
  component (fall back to the current sampling). Alternatives: our current
  Afforest-like sampling; ConnectIt's BFS sampling.
- Cheapest falsifiable test: a lab arm in P5 or the WCC part of m3-22 — orkut,
  twitter-sym and Friendster at 16 threads, FastCC-style sampling against our `cc` and
  GAP's Afforest, labels hash-identical after canonicalization. Kill if under 1.3× over
  our `cc` on twitter-sym and Friendster.
- Streamed form: the pull phase reads each unlabelled vertex's list once per round, so
  it is a fit for a semi-external run only if rounds are few (TW: most labels in round 2,
  Fig. 8). Not a reason to change T8.

**Safe claims and do-not-claim.** Safe: "FastCC is 1.3–3.1× faster than GAP's Afforest
on four real power-law graphs at 64 cores with HBM (Jia et al. 2026, Table 3), and
1.3–3.5× on DDR5 at 96 cores (Table 5)." Do not claim "10–55× over ConnectIt": that
figure is a mean over twelve baselines, most of them non-sampling.

**Citation leads.** vGraph (NUMA-aware BFS sampling, [17]); ECL-CC CPU; ConnectIt's
BFS sampling; GreenGraph500 entries using FastCC.

**Decision proposed.** experiment (a lab arm, P5 / m3-22): the gap to the frontier is
real but moderate, and the design keeps the unique answer.

## jiang-2026-toggletree

```yaml
title: Toggle Tree: A New Data Structure for Efficient Parallel Graph Processing
authors: Xinjian Jiang, Youzhe Liu, Yan Gu, Yihan Sun
year: 2026
venue: arXiv preprint 2611.33738 v1 (25 Nov 2026; header says PPoPP'27, not verified)
arxiv: 2611.33738
record: s2:aff835e639715e91114a557d1976d9c3f2f9e1a4
fulltext: https://arxiv.org/pdf/2611.33738
local: /home/tux/graphlab/papers/r2-kernels/2026-jiang-toggletree.pdf sha256:0481e56850895959243cbae8afb4d45a16c40002543fe41d9848bbbb558a2435
code: https://github.com/ucrparlay/toggle-tree @ bcac09721b9891ae6c19bc6e2c8b5654bfe83bde (MIT; cloned to /home/tux/graphlab/scratch/competitors/toggle-tree, read 2026-11-30)
read: full
read_parts: [§1–5, Alg. 2, 7, 8, Tables 2–4, Figs. 3–5; proofs, colouring and wBFS skimmed] (delegated; Table 4 orkut and Friendster k-core rows re-checked by the area author); code read by the area author: include/toggle/data_structures/index_set.h:1–203, include/toggle/algorithms/graph/k_core.h:1–169, breadth_first_search.h:1–240, benchmarks/graph/breadth_first_search/tree/test.cpp
retrieved: 2026-11-30
area: r2-kernels
cites: [liu-2025-kcore, wang-2023-scc]
cited_by: []
```

**Problem and contract.** A vertex-subset structure for frontiers and active sets: hierarchical 64-bit masks with atomic fetch_or/fetch_and, ForEach and Reduce that skip empty subtrees, and an IndexMap with ExtractMin.

**How it works.** k-core is Liu et al.'s online peeling with the active set and frontiers as Toggle Trees (sampling and VGC kept). BFS is direction-optimizing, distances only.

**Results, with their conditions.** 4 × Xeon Gold 6252, 192 hyper-threads, mean of 5 (Table 4). k-core orkut: Toggle Tree 0.265 s, PASGAL 0.435, ParK 0.515, PKC 0.504, GBBS 1.17. k-core Friendster: 2.67 vs PASGAL 3.14, GBBS 5.77. Orkut BFS 0.00730 vs GBBS 0.00743, GAP 0.00894. BFS (distances, undirected), geomean over 20 graphs: 0.089 s vs PASGAL 0.238 and GAP 0.463 (the gaps reader's arithmetic); large gains on roads (PL 0.858 vs PASGAL 3.87 s), none on orkut. Replacing hash bags only: k-core 1.69× (Table 3). All implementations give bitwise-identical outputs (§5).

**Code check (area author, 2026-11-30).**
- `IndexSet` (index_set.h): `layers` arrays of u64 words, about n·(1 + 1/64 + …) bits.
  Leaf insert/remove is `fetch_or`/`fetch_and`; a parent word changes only when a leaf
  word goes from 0 to non-zero or back, and the parent is updated with `fetch_add` /
  `fetch_sub` of the bit, not with or/and. So concurrent insert and remove in the same
  word give the right final state (the adds and subtracts commute), but a reader running
  at the same time can see a transient carry. The algorithms keep inserts and removes on
  one set in separate phases. `for_each` and `reduce` visit set bits in index order.
- k-core (k_core.h) is **not** Liu et al.'s algorithm with the sets swapped. The paper
  says it adopts Liu's "sampling for large-degree nodes" (§5.1); the code instead keeps
  an exact per-worker share of the remaining degree for nodes above 8,192 (`shards`,
  workers × hubs × 8 B), re-split when a share runs out (lines 46–68, 73–92, 150–162).
  This is deterministic in its result and uses no random numbers. Peeling is
  `fetch_sub` with an undo when the degree is already at k (lines 32–36). Local search
  is VGC-like: a 128-entry local queue, recursion depth 8, and a parallel loop for lists
  of degree ≥ 128 (lines 103–149). When the frontier stays empty `2·log2 n` times, k
  jumps to the minimum remaining degree by a `reduce` over the active set (line 71).
  State: coreness 4 B + `place` 4 B per node + five sets (about 5 bits per node) + shards.
- BFS (breadth_first_search.h) has a **tree (parent) variant** that the paper does not
  report: top-down `write_min` on a packed u64 (distance << 32 | parent), so each node
  keeps the smallest parent at the smallest distance; bottom-up takes the first
  in-neighbour already visited before this round (with sorted lists, the smallest at
  d − 1); the high-diameter mode keeps the same packed `write_min` (lines 133–240).
  Memory: 8 B per node for distance and parent together.
- Consequence for the ratios: Table 4's ~2× over PASGAL compares two implementations
  that differ in more than the set structure (sharded exact counters vs sampling, local
  queue). The set-only effect is Table 3: 1.69× for k-core with VGC and most other
  optimizations switched off in both versions.

**Limits.** Same group as the baselines; one machine (4 sockets, 192 hyper-threads, where
atomic contention on shared counters and hash bags costs more than on our one socket); a
log log n work factor; a preprint 5 days old.

**Takeaways for Everygraph.** T5: the BFS tree variant is a public implementation of the
design proposed in T5 (packed distance/parent `write_min` top-down, first visited
in-neighbour bottom-up); it confirms the design is practical, not its speed (no
published parent numbers). T6: hub degrees can be kept exact with per-worker shares
instead of sampling, which keeps the kernel free of random numbers (our determinism
contract needs no seed for it). About one bit per node per set plus about 1.6% for upper levels: O(n) bits, far better for our budget than hash bags (≥ 120 B per node in Parallel-KCore). ForEach visits in index order: canonical frontier listing. Our `NodeSet` is already a 2-level bitset with a summary level (engine.txt Q3), so the idea is close to what we have; the difference is the deeper hierarchy, atomic set operations and ExtractMin. Test: k-core on orkut with our frontier and active set as a hierarchical bitset; reject if not below Parallel-KCore's 0.455 s on our machine.

**Safe claims and do-not-claim.** Safe: "hierarchical bitsets as frontiers (Jiang et al. 2026, preprint)." Do not claim peer review or a ratio on our machine.

**Citation leads.** hibitset (Rust crate); Ligra dense/sparse frontiers.

**Decision proposed.** experiment (k-core first, with hierarchical sets and sharded exact hub counters as separate arms; then BFS frontiers and the parent variant in P2).

## kabir-2017-pkc

```yaml
title: Parallel k-Core Decomposition on Multicore Platforms
authors: Humayun Kabir, Kamesh Madduri
year: 2017
venue: IPDPSW (ParSocial) 2017, 1482–1491
doi: 10.1109/IPDPSW.2017.151
record: crossref:10.1109/IPDPSW.2017.151
fulltext: owner download (IEEE Xplore), 2026-11-30
local: /home/tux/graphlab/papers/r2-kernels/2017-kabir-pkc.pdf sha256:12790e575ce1dc2690f14bb35ded1d249c9890673f9228a68fffa07f27f1c53c
code: https://github.com/humayunk1/PKC (not read)
read: full
read_parts: [§I–V, Algs. 1–2, Tables I–II, Figs. 1–9]
retrieved: 2026-11-30
area: r2-kernels
cites: [dasari-2014-park, montresor-2013-distkcore, khaouid-2015-kcore-pc]
cited_by: [liu-2025-kcore, jiang-2026-toggletree]
```

**Problem and contract.** Core numbers of an undirected graph on a shared-memory
multicore. Unique answer.

**How it works.** ParK (Alg. 1) with two changes (Alg. 2):
- **No sub-level barriers.** Each thread scans its static slice of `deg` for vertices at
  level l into a private buffer of n/threads entries, then peels them itself: an atomic
  decrement of each neighbour above l (re-increment if a race takes it below l); a
  neighbour that reaches l goes into the same private buffer. One barrier per level
  (k_max in total, against k_max + 2·Σ sub-levels in ParK). No atomics for appends.
- **Compaction.** When a fraction f = 0.98 of the vertices is peeled, build a smaller
  `newDeg` and the induced subgraph on the remaining vertices, finish on it, copy back.
Work O(k_max·n + m) before compaction.

**Results, with their conditions.** 4 × Xeon E7-8837 (32 cores, 2011), 512 GB, icc -O3,
OpenMP, static scheduling, mean of several runs. 17 graphs (11 M to 1.95 G edges).
- One thread (Fig. 3): geomean speed-up over BZ 2.29 (ParK 0.71, MPM 0.27).
- 32 threads (Table II): com-orkut 2.38 s (ParK 3.49), soc-friendster 31.32 s (ParK
  35.51), sk-2005 15.44 (86.60), webbase-2001 5.47 (52.70). Geomean over single-thread
  ParK: PKC 15.89, ParK 5.65, MPM 3.76 (Fig. 5); the 2.81× of the abstract is PKC over
  ParK. Best at 24 threads (19.44); worse at 32 (load imbalance: max/average edges per
  thread 1.15–6.92, geomean 1.94).
- Large gains on web graphs with high k_max (indochina-2004 k_max 6869, 98% of vertices
  in the first 87 levels); small on social graphs (Friendster 1.13× over ParK).
- Ligra's k-core was "two to three orders of magnitude" slower (not shown).

**Limits.** Authors: static partitioning, load imbalance, f fixed by hand. Ours: 2011
hardware; baselines are the authors' own implementations of ParK and MPM.

**Naming.** "PKC" here is Kabir and Madduri's code. The orkut reference row in our
official file (0.455 s) is Liu et al.'s **Parallel-KCore**, not this code; Liu's Table 2
and Toggle Tree's Table 4 report this PKC on orkut at 0.810 and 0.504 s (192
hyper-threads; the two disagree).

**Takeaways for Everygraph.**
- No change to T6: Liu's local queues contain PKC's barrier idea, and the frontier
  (Toggle Tree, Parallel-KCore) is measured against it.
- One budget idea for the streamed k-core (T7, P8): **peel the low levels, then compact.**
  After most vertices are peeled, the induced subgraph of the rest may fit the memory
  budget. Our `kcore.rs` could switch from streamed passes to an in-RAM peel on that
  subgraph. Condition: the remaining subgraph's edges fit. Its size on social graphs is
  not known (98% of vertices may still leave a large share of edges). Cheapest test: in
  P8, count the edges of the induced subgraph above each level on orkut, twitter-sym
  and Friendster (a load-independent count).

**Safe claims and do-not-claim.** Safe: "PKC was 2.81× faster than ParK (geomean of 17
graphs, 32 cores, 2011 Xeon; Kabir and Madduri 2017)." Do not attribute the 0.455 s orkut
reference to PKC.

**Citation leads.** PKT (truss, same authors); Liu et al. 2025; Toggle Tree.

**Decision proposed.** none (historical baseline); P8 may add the compaction count.

## kamvar-2003-blockrank

```yaml
title: Exploiting the Block Structure of the Web for Computing PageRank
authors: Sepandar Kamvar, Taher Haveliwala, Christopher Manning, Gene Golub
year: 2003
venue: Stanford technical report
record: none found by API (technical report)
fulltext: Stanford report via the Wayback Machine
local: /home/tux/graphlab/papers/r2-kernels/2003-kamvar-blockrank.pdf sha256:c8c31ebda0a5bcde36ddfc2b7b831be05579dff1aa79f8329e9d1525903ffa19
read: partial
read_parts: [§4–6, Tables 5–7] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: []
```

**Problem and contract.** Not covered at this read depth.

**How it works.** Local PageRank per host, then PageRank on the host graph; their combination is the start vector of a normal power iteration (same fixed point).

**Results, with their conditions.** Table 7: iterations 28 → 18 on LargeWeb, 50 → 27 on Stanford/Berkeley. Table 6 wall time on LargeWeb: standard 180 min, URL-sorted 88 min, BlockRank 81 min including 25 min of setup: almost all of the 2× comes from the sorted order, 7% from BlockRank.

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** A good start vector is the useful part; a previous result (warm start) is the cheap deterministic form.

**Safe claims and do-not-claim.** Do not claim BlockRank halves PageRank time: the order does.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** reject.

## kamvar-2003-extrapolation

```yaml
title: Extrapolation Methods for Accelerating PageRank Computations
authors: Sepandar D. Kamvar, Taher H. Haveliwala, Christopher D. Manning, Gene H. Golub
year: 2003
venue: WWW 2003
doi: 10.1145/775152.775190
record: crossref:10.1145/775152.775190
fulltext: https://web.archive.org/web/2020id_/https://nlp.stanford.edu/pubs/extrapolation.pdf (author page archived; the host refuses connections from this machine)
local: /home/tux/graphlab/papers/r2-kernels/2003-kamvar-extrapolation.pdf sha256:3ebb99abb0ef0d7100e42eecd133acf4edeed3df9d0f3980d4189d31df518c5a
code: none
read: partial
read_parts: [§3, §5, §6, figure captions] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: []
```

**Problem and contract.** Fewer power iterations for PageRank by extrapolating the iterates.

**How it works.** Aitken: componentwise Δ² on three iterates. Quadratic extrapolation: assume the iterate is a combination of three eigenvectors and subtract the estimates of the second and third, from four iterates and a small least-squares solve; applied periodically.

**Results, with their conditions.** LargeWeb (80 M nodes, about 1 B links), one Athlon 1.5 GHz, L1 residual. Quadratic extrapolation saves 23% of wall time at c = 0.90 to 1e-3 (Fig. 3), 31% at 0.95 (Fig. 4), 69% at 0.99 to 1e-2 (Fig. 5). No result at c = 0.85; Golub and Greif (2006) state there is no gain at 0.85.

**Limits.** 3–4 extra vectors of n; residual spikes; Aitken may not converge if applied too often.

**Takeaways for Everygraph.** Deterministic with fixed-order dot products and the same fixed point, but the gain at damping 0.85 (our default and LDBC's) is unproven and likely small (inference).

**Safe claims and do-not-claim.** Safe: "Quadratic extrapolation saved 23–69% of time at damping 0.90–0.99 on an 80 M-node web graph." Do not claim any gain at 0.85.

**Citation leads.** Golub–Greif 2006 (golub-2006-arnoldi); McSherry WWW'05 (ACM, missing); Brezinski–Redivo-Zaglia vector extrapolation.

**Decision proposed.** reject at damping 0.85; monitor if damping ≥ 0.95 becomes a use case.

## kamvar-2004-adaptive

```yaml
title: Adaptive Methods for the Computation of PageRank
authors: Sepandar Kamvar, Taher Haveliwala, Gene Golub
year: 2004
venue: Linear Algebra and its Applications 386
doi: 10.1016/j.laa.2003.12.008
record: crossref:10.1016/j.laa.2003.12.008
fulltext: Stanford preprint via the Wayback Machine
local: /home/tux/graphlab/papers/r2-kernels/2003-kamvar-adaptive.pdf sha256:b7a33aa7567a35ad801d9b621e91c8b77c04bbad573d5837639eb601fa2b80d1
read: partial
read_parts: [§4–6, Fig. 4] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: []
```

**Problem and contract.** Skip pages that have converged.

**How it works.** A page is frozen when |Δx_i|/x_i < 1e-3; its rows (and in MAPR its out-contributions) are filtered out of the matrix periodically; phases with tightening tolerances.

**Results, with their conditions.** LargeWeb (80 M nodes): MAPR cuts work by 26.2–27.8% and wall time by 20.3–21.6% to L1 residual 1e-3–1e-4 (Fig. 4). The iteration count rises slightly. A later replication (puzzlef/pagerank-optimization README, MIT) found no average gain from skipping converged vertices once the error is counted (README claim, not re-run).

**Limits.** Changes the fixed point unless a final full sweep runs; filtering rewrites the edge set.

**Takeaways for Everygraph.** Incompatible with our exact, deterministic contract.

**Safe claims and do-not-claim.** Do not claim: "skipping converged vertices speeds PageRank" without the error it introduces.

**Citation leads.** Sahu's dynamic frontier (sahu-2024-dynfrontier).

**Decision proposed.** reject.

## karczmarz-2025-detscc

```yaml
title: A Deterministic Work-Depth Tradeoff for Strongly Connected Components
authors: Adam Karczmarz, Bartłomiej Lewandowski
year: 2025
venue: SPAA 2025, 34–45
doi: 10.1145/3694906.3743350
record: crossref:10.1145/3694906.3743350
fulltext: owner download (ACM DL, CC BY 4.0), 2026-11-30
local: /home/tux/graphlab/papers/r2-kernels/2025-karczmarz-detscc.pdf sha256:7499443dbfd9f67fba7ec704d21c84069d508cbe432d282ce81df60e49e0311a
read: full
read_parts: [§1–3 in full; §4–5 (algorithm, nearby-list structure, charging argument) read for structure, proofs not checked]
retrieved: 2026-11-30
area: r2-kernels
cites: [wang-2023-scc]
cited_by: []
```

**Problem and contract.** SCCs in the work-depth model **without randomness in the
algorithm**: Õ(n·t² + m) work and Õ(n/t) depth for any t ∈ [1, n] (Theorem 1.1),
answering an open question of Spencer (1997).

**How it works.** A divide-and-conquer on forward and backward searches over Spencer's
"nearby lists" structure, reused across searches, with early termination, reverted work
and a potential-based charge.

**Results, with their conditions.** Theory only; no implementation.

**Limits.** Õ(n·t²) work is far above O(m) for any useful depth; the structure has
costly preprocessing.

**Takeaways for Everygraph.** None. "Deterministic" here means an algorithm with no
random choices. Our contract asks for a deterministic **output**, which the SCC answer
gives for free (components are sets; labels are made canonical) and which seeded
random pivots keep.

**Safe claims and do-not-claim.** Do not cite as evidence that determinism costs work in
practice.

**Citation leads.** Schudy's reduction; Spencer 1997.

**Decision proposed.** reject (theory; no decision depends on it).

## khaouid-2015-kcore-pc

```yaml
title: K-Core Decomposition of Large Networks on a Single PC
authors: Wissam Khaouid, Marina Barsky, Venkatesh Srinivasan, Alex Thomo
year: 2015
venue: PVLDB 9(1)
doi: 10.14778/2850469.2850471
record: crossref:10.14778/2850469.2850471
fulltext: https://www.vldb.org/pvldb/vol9/p13-khaouid.pdf
local: /home/tux/graphlab/papers/r2-kernels/2015-khaouid-kcore-pc.pdf sha256:e147e57c593dc8407395004ef307a7b16418097a349947f9c9eaf5eccf83d199
read: full
read_parts: [§1–7, Alg. 1–7, Tables 1–3, Figs. 2–3] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [montresor-2013-distkcore]
cited_by: []
```

**Problem and contract.** Not covered at this read depth.

**How it works.** Montresor's iteration on GraphChi and on WebGraph (in-RAM vertex array, compressed graph through mmap with forward skips, in-place updates); BZ on WebGraph.

**Results, with their conditions.** i7 2.2 GHz, 8 GB, HDD. Passes (Table 1): LJ 53, uk-2005 250, twitter-2010 63, BerkStan 243, roadNet-TX 122; under 1% of vertices updated after about 20 passes (Fig. 3). EMcore on TW 25,447 s at 6 GB, crash at 4 GB.

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** Independent pass counts close to SemiCore's (TW 63 vs 62). Test: our streamed h-index pass count on twitter within ±20% of 63 with in-place id-order updates.

**Safe claims and do-not-claim.** Do not quote the WebGraph Montresor times (figure only).

**Citation leads.** Not covered at this read depth.

**Decision proposed.** adopt as corroborating evidence for m3-03.

## kollias-2006-asyncpagerank

```yaml
title: Asynchronous iterative computations with web information retrieval structures: the PageRank case
authors: Giorgos Kollias, Efstratios Gallopoulos, Daniel B. Szyld
year: 2006
venue: arXiv cs/0606047
arxiv: cs/0606047
record: arxiv:cs/0606047
local: /home/tux/graphlab/papers/r2-kernels/2006-kollias-asyncpagerank.pdf sha256:326bd54810091dbf9556633bf40c5e0df5ac03e8504bb929c84a6b9af04a4ba0
read: abstract
read_parts: [skim] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: []
```

**Problem and contract.** Not covered at this read depth.

**How it works.** Not covered at this read depth.

**Results, with their conditions.** Asynchronous block iterations on a cluster, Stanford web (282 k). Not relevant to determinism.

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** Not covered at this read depth.

**Safe claims and do-not-claim.** Not covered at this read depth.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** reject.

## koohi-2021-ihtl

```yaml
title: Exploiting In-Hub Temporal Locality in SpMV-based Graph Processing
authors: Mohsen Koohi Esfahani, Peter Kilpatrick, Hans Vandierendonck
year: 2021
venue: ICPP 2021
doi: 10.1145/3472456.3472462
record: crossref:10.1145/3472456.3472462
fulltext: https://blogs.qub.ac.uk/DIPSA/wp-content/uploads/sites/14/2023/02/htl_8.pdf
local: /home/tux/graphlab/papers/r2-kernels/2021-koohi-ihtl.pdf sha256:4944e41d0f25296d8d2c2cbf380fc8a8a2a1d4a596af33cf7326e5bc339096e3
code: not public (LaganLighter at 137ac08825e5 has no iHTL)
read: full
read_parts: [§1–5, Alg. 3, Tables 2, 4, 5, Figs. 7–8] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [zhang-2018-graphit, sun-2017-graphgrind, nguyen-2013-galois]
cited_by: []
```

**Problem and contract.** SpMV-style PageRank (f64) where in-hubs cause most random reads.

**How it works.** Relabel: in-hubs first, then vertices with edges to hubs, then the rest. In-edges of hubs go into "flipped blocks" of H hubs (H = L2 / vertex size: 128 K for f64 on 1 MB) traversed in push direction into per-thread buffers, then merged; all other in-edges are pulled as usual. A new block is added only while it keeps half of the first block's source set (§3.3).

**Results, with their conditions.** 2 × Xeon Gold 6130 (32 cores, 1 MB L2, 22 MB L3 per socket). Friendster (65 M nodes, 1.8 B edges), per iteration (Fig. 7): iHTL 627 ms, GraphIt pull 858, Galois 885, GraphGrind 1149; relabel-then-pull (Fig. 8): Rabbit 652, GOrder 682. Table 5: 16 flipped blocks, minimum hub degree 192, flipped blocks hold 45% of edges and take 22% of time. Table 4: topology 7.5 → 10.7 GiB (+42%). Table 2: preprocessing about 9.3 iterations. On average 1.5–2.4× over pull.

**Limits.** Over Rabbit order plus pull the gain on Friendster is 1.04× (627 vs 652 ms, Fig. 8); preprocessing costs about 9 iterations; buffers per thread.

**Takeaways for Everygraph.** A hybrid that fits a compressed stream: the non-hub in-lists stay as today (same order, same lanes); hub sums become sums of per-chunk partials, deterministic if the source chunks are fixed by data and merged in chunk order, but their bits differ from today's (a new contract version for hubs, or lane-exact merging). It is the partial form of the partition-centric idea, applied only where the random reads concentrate.

**Safe claims and do-not-claim.** Safe: "iHTL ran a Friendster PageRank iteration in 627 ms against 858 ms for GraphIt's pull on 2 × Gold 6130 (Fig. 7)." Do not claim a large gain over a good order: 1.04× over Rabbit order plus pull.

**Citation leads.** LaganLighter; "Locality analysis of graph reordering" (IISWC'21, not obtained); Graptor (ICS'20, closed); soft-float formats (ICS'22, closed).

**Decision proposed.** experiment, as an arm of the #22 prototype (hub-only flipped blocks).

## koohi-2021-locality

```yaml
title: Locality Analysis of Graph Reordering Algorithms
authors: Mohsen Koohi Esfahani, Peter Kilpatrick, Hans Vandierendonck
year: 2021
venue: IISWC 2021, pp. 101–112
doi: 10.1109/IISWC53511.2021.00020
record: crossref:10.1109/iiswc53511.2021.00020
fulltext: author copy supplied in /home/tux/graphlab/papers/found/ (found.tsv)
local: /home/tux/graphlab/papers/r2-kernels/2021-koohi-locality.pdf sha256:7c76eab048eb518b17690cb642b2adf233d606df87ac8f23155bd189c38fb874
code: none read
read: full
read_parts: [§I–X, Tables I–VII, Figs. 1–6]
retrieved: 2026-11-30
area: r2-kernels
cites: [koohi-2021-ihtl]
cited_by: []
```

**Problem and contract.** How three reordering algorithms (SlashBurn, GOrder, Rabbit Order)
change the locality of a pull SpMV (PageRank's inner loop), per degree class. Same
arithmetic; only vertex ids change.

**How it works.** A trace-driven L3 simulator (SimpleScalar, BRRIP/SRRIP) per degree
class; a spatial metric (N2N AID, the mean gap between consecutive in-neighbour ids);
"effective cache size" (the share of L3 that holds randomly read vertex data); real runs
with PAPI counters.

**Results, with their conditions.** 2 × Xeon Gold 6130 (16 cores each, 22 MB L3), no
hyper-threading, 8-byte vertex data, own pull SpMV with edge-balanced partitions and work
stealing (1.2–2.1× faster than GraphGrind, GraphIt and Galois on PageRank, §III-B).
- Table IV, ms per pull SpMV, baseline / SlashBurn / GOrder / Rabbit Order:
  Friendster (65 M, 1.8 B) 771 / 761 / 578 / 667; Twitter MPI (41 M, 1.5 B) 354 / 339 /
  299 / 366; WebCC 438 / 414 / 311 / 297. Web graphs in their own order gain little or
  lose (SlashBurn makes them 1.3–1.7× slower).
- Table II, preprocessing on Friendster: SlashBurn 75 s, GOrder 4,894 s (one thread),
  Rabbit Order 139 s with 108 GB of memory.
- Reordering does not improve the locality of hubs (§VI-D); RO raises thread idle time on
  some graphs (Table IV, UU).
- Table VI: social networks traverse faster in pull (CSC), web graphs in push (CSR).

**Limits.** Their Friendster is NetworkRepository's ordering, which may differ from SNAP's.
One SpMV kernel; time per iteration excludes preprocessing. Two-socket machine.

**Takeaways for Everygraph.** On Friendster, the best reordering buys 1.33× per pull
iteration (GOrder) at 81 minutes of one-thread preprocessing; Rabbit Order buys 1.16×
for 139 s and 108 GB. This is smaller than what blocking gives on the same graph class
(DPB 1.75×, beamer-2017-propagation). It supports T3 and T10 of the synthesis: on social
graphs, change the access pattern (blocking, partition-centric), not the ids.
- Where: P1 expectations; the r5 ordering decision (m1-14).
- Cheapest test: none needed for r2; r5 owns orderings.

**Safe claims and do-not-claim.**
- Safe: "On a 2 × 16-core Skylake, GOrder sped a Friendster pull SpMV from 771 to 578 ms
  after 4,894 s of preprocessing (Koohi Esfahani et al. 2021, Tables II and IV)."
- Do not claim: the factor for SNAP's Friendster order or for our machine.

**Citation leads.** iHTL (carded); Thrifty Label Propagation (Cluster'21, missing);
SlashBurn, GOrder, Rabbit Order (r5).

**Decision proposed.** monitor (supports existing takeaways; no new experiment).

## koohi-2022-lotus

```yaml
title: LOTUS: Locality Optimizing Triangle Counting
authors: Mohsen Koohi Esfahani, Peter Kilpatrick, Hans Vandierendonck
year: 2022
venue: PPoPP 2022
doi: 10.1145/3503221.3508402
record: crossref:10.1145/3503221.3508402
local: /home/tux/graphlab/papers/kernels/2022-koohi-lotus.pdf sha256:429946f7a8dbcd530b9787677ebf04d1303294a61ba4665ba31492482a09c024
code: not released (LaganLighter @ d2730ca44e8e472e93e1d62e0ee723f0bb2542ab, GPL-3.0, docs/8.0-lotus.md: "Source code: To be added")
read: full
read_parts: [§1–7, Algs. 1–3, Tables 1–9, Figs. 4–9] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [shun-2015-triangles]
cited_by: []
```

**Problem and contract.** Not covered at this read depth.

**How it works.** The 64K highest-degree nodes are hubs; a 256 MB triangular bit array of hub–hub edges; hub neighbours as u16 ids, non-hub as u32; three phases (hub pairs probed in the bit array, hub–non-hub intersections, non-hub merge); squared edge tiling.

**Results, with their conditions.** End-to-end including preprocessing (Table 5). 2 × Gold 6130 (32 cores): Twitter-2010 Lotus 6.7 s, GAP 32.7, GBBS 32.8; Friendster 56.7 vs 70.5 vs 76.4. Epyc 7702 (128 cores): Friendster 23.8 vs GBBS 24.5. Averages 2.2× over GBBS, 3.8× over GAP. Table 4: Friendster 4,173,724,142 triangles.

**Limits.** Gains shrink with large L3 and low skew (Friendster: 7.6% of edges touch a hub). Count only. No code.

**Takeaways for Everygraph.** An optional optimization for skewed graphs after the #51 baseline; the bit array and u16 lists are derived artifacts to declare to the planner. Test: hub-edge share on twitter-2010 vs Friendster; implement only above about 40%. Its Table 4 verifies #51's Friendster count.

**Safe claims and do-not-claim.** Do not claim it helps on Friendster or that it is reproducible (no code).

**Citation leads.** iHTL (koohi-2021-ihtl); GAP's WorthRelabelling heuristic.

**Decision proposed.** defer; experiment on twitter-2010 after #51.

## lakhotia-2018-pcpm

```yaml
title: "Accelerating PageRank using Partition-Centric Processing"
authors: Kartik Lakhotia, Rajgopal Kannan, Viktor Prasanna
year: 2018
venue: USENIX ATC 2018 (arXiv 1709.07122 is the longer version)
doi: none (USENIX open access)
arxiv: 1709.07122
fulltext: https://www.usenix.org/conference/atc18/presentation/lakhotia
local: /home/tux/graphlab/papers/kernels/2018-lakhotia-pcpm-atc.pdf sha256:c6dd1af538c300bb5bad0c9baeb12b50beaa3bc3801b4b7000a4afa6a2786614; /home/tux/graphlab/papers/kernels/2017-lakhotia-pcpm.pdf sha256:6b322b3559890c5b629da422c925bb9d9daae73fee609a198b9fcc4f021f8005
code: https://github.com/kartiklakhotia/pcpm @ bef886ca10eb2a9f6d7efef761a4820b8749f412 (NO LICENCE FILE: read only, copy nothing)
read: full
read_parts: [ATC §1–7, Alg. 1–5, Tables 1–8, Figs. 1–11 (read in full by the area author on 2026-11-30, continuation round); code src/pcpm/pr.cpp allocation sites lines 69–255]
retrieved: 2026-11-30
record: openalex:pending (USENIX ATC 2018; arXiv 1709.07122)
cites: [beamer-2017-propagation]
cited_by: [lakhotia-2020-gpop]
area: r2-kernels
```

**Problem and contract.** PageRank (f32 values, u32 ids, damping 0.15 as teleport) with
fewer DRAM bytes and no random DRAM access. It is the PageRank-only predecessor of GPOP
(lakhotia-2020-gpop).

**How it works.** The same partition-centric scatter/gather as GPOP's PC mode: index-cut
partitions of 256 KB of values; the PNG (one entry per source and neighbouring
partition); one value per PNG entry into bin (p, q); gather reads values with a
precomputed destination-id stream flagged at each new source. The code sizes the value
bins by the PNG count and the destination bins by the edge count
(src/pcpm/pr.cpp:198–230): 4 B per PNG entry + 4 B per edge, plus the PNG (4 B per
entry), plus the CSR.

**Results, with their conditions.** 2 × 8-core Xeon E5-2650 v2 (Ivy Bridge), 16 threads,
25 MB L3 per socket, 256 KB L2, read 59.6 GB/s (Table 3). All counts are 4-byte types.
- Table 5, s per iteration, own pull baseline (PDPR) / propagation blocking (BVGAS) /
  PCPM: twitter (61.58 M, 1,468 M) 1.83 / 1.11 / 0.45; sd1 (94.95 M, 1,937 M)
  1.97 / 1.49 / 0.59; gplus 0.44 / 0.38 / 0.16.
- Table 7, GB moved per iteration, original order: twitter 68.2 / 28.8 / 19.4 (46.4,
  19.6, 13.2 B per edge, arithmetic); with GOrder 31.6 / 28.2 / 13.4.
- Table 6: twitter has 722.4 M PNG entries for 1,468.4 M edges (r = 2.03).
- Fig. 8: sustained bandwidth 42.4 GB/s on average for PCPM, 33.1 for pull, 26 for PB.
- Table 8: preprocessing 0.7 s on twitter, about 1.5 iterations of PCPM.
- Fig. 10–11: partitions above L2 (256 KB) cut DRAM bytes but raise time, because the
  values then come from L3.
- The pull baseline is their own code, not GAP's; Friendster is not in the set.
- Checked in the full read: 20 iterations, mean of 5 runs, 16 cores; BVGAS is their own
  re-implementation of propagation blocking with destination ids written once (DPB in
  Beamer's terms), 256 KB bins; times exclude preprocessing (Table 8 lists it). PCPM's
  gather walks the destination stream and advances the update pointer by the MSB of
  each id (Alg. 4, branch-free), so ids are limited to 2^31.
- Cross-paper scale check (not a ratio): GAP's pull on the same twitter took 1.02 s per
  iteration and Beamer's DPB 0.69 s on a 3.3 GHz E5-2667 v2 (beamer-2017-propagation
  Table III), against PDPR 1.83 s and BVGAS 1.11 s here on a 2.6 GHz E5-2650 v2. Against
  a GAP-class pull, PCPM's gain on twitter is nearer 2× than 4.1× (inference across two
  machines of the same generation).

**Limits.** Extra memory of about 8–12 B per edge beyond the CSR. All in RAM. Gains are
smaller on graphs with good order (web: PCPM 0.21 s = pull 0.21 s). Ivy Bridge, a
2-socket machine; no NUMA handling described.

**Takeaways for Everygraph.** The same as lakhotia-2020-gpop, item 1: a deterministic
partition-centric PageRank strategy. Two specific points:
- The leaner allocation (values sized by PNG, not by edges) is the form to prototype.
- The L2-versus-L3 trade (Fig. 11) must be re-measured on Zen 4: 1 MB L2 per core,
  32 MB L3 per 8-core CCD. With our 4 lanes per node in cache, a 1 MB L2 holds 65,536
  nodes for f32.

**Safe claims and do-not-claim.**
- Safe: "On a 2 × 8-core Ivy Bridge, PCPM ran a twitter PageRank iteration in 0.45 s
  against 1.11 s for propagation blocking and 1.83 s for the authors' pull (Table 5)."
- Do not claim: a speed-up over GAP: the pull baseline is the authors' own code, and
  it is about 1.8× slower than GAP's pull on the same graph (cross-paper).

**Citation leads.** G-Store (smallest-bit representation, ref. [18]); GOrder (ref.
[39]); edge-partitioning models (refs. [21, 8]); citers in HBM and disk-based PageRank.

**Decision proposed.** experiment, together with GPOP (one prototype). The repository has
no licence: no code may be reused, and no build should be shipped from it.

## lakhotia-2020-gpop

```yaml
title: "GPOP: A Scalable Cache- and Memory-efficient Framework for Graph Processing over Parts"
authors: Kartik Lakhotia, Rajgopal Kannan, Sourav Pati, Viktor Prasanna
year: 2020
venue: ACM Transactions on Parallel Computing 7(1), 2020 (read as arXiv v3; a short version is PPoPP'19, DOI 10.1145/3293883.3299108)
doi: 10.1145/3380942
arxiv: 1806.08092v3 (2019-11-19)
fulltext: https://arxiv.org/abs/1806.08092v3
local: /home/tux/graphlab/papers/kernels/2018-lakhotia-gpop.pdf sha256:394b92e82d271097270efc642211c36d2c2a842eaada08aaf05ae844b550ddbe
code: https://github.com/souravpati/gpop @ 3feaee73f7c8c53fba01b5781d34e9790275605a (MIT)
read: full
read_parts: [arXiv v3 §1–8, Alg. 1–7, Tables 1–4, Figs. 1–7; code include/pcp.h, include/partition.h, include/gas.h (scatterPC, gatherPC, gatherDense, gather, densityCheck), include/graph.h (read_csr, types), pr/pr.cpp, pr/makefile]
retrieved: 2026-11-30
record: crossref:10.1145/3380942 (openalex:W3011374900)
cites: [lakhotia-2018-pcpm, beamer-2017-propagation, shun-2013-ligra, nguyen-2013-galois]
cited_by: []
area: r2-kernels
```

**Problem and contract.** A shared-memory framework for iterative graph algorithms
(PageRank, BFS with parents, Bellman-Ford SSSP, label-propagation connected components,
parallel Nibble). The goal is cache efficiency and sequential DRAM access without
reordering the graph. PageRank in the evaluation: f32 values, u32 ids (pr.cpp:20–63,
graph.h:20–30), 10 iterations, no convergence test. The PageRank formula in the code is
the unnormalized form `0.15 + 0.85·Σ` with no dangling-mass handling (pr.cpp:20, 43, 59).
It is not our S1 formula.

**How it works.**
- Vertices are cut by index into k equal parts ("partitions"). The partition width is a
  power of two, at most 256 KB of f32 values (65,536 nodes), and at least 4·threads parts
  (pcp.h:27, 109–117). No reordering and no graph partitioner (§3.1.1).
- Each iteration has a Scatter and a Gather phase. A thread owns one partition at a time,
  so neither phase uses atomics or locks (§3, Alg. 2).
- Messages go into bins, one bin per (source partition p, destination partition q).
- Two scatter modes, chosen per partition and per iteration by a cost model (§3.2,
  Eq. 1; code `densityCheck`, gas.h:164–168, constants 28, 10.5, 2.67, 4):
  - source-centric (SC): only active vertices write (value, destination id) pairs, the
    propagation-blocking form;
  - partition-centric (PC): every vertex of p writes one value per neighbouring partition
    q, in q order. The destination ids are written once in preprocessing and reused.
- The PC layout is the "PNG" (partition-node bipartite graph): for each (p, q), the list
  of sources in p that have at least one out-neighbour in q (partition.h:87–166). One
  value is written per PNG entry, not per edge. The paper calls the ratio
  edges/PNG entries the aggregation factor.
- Gather for partition q reads bin[0][q], bin[1][q], … in order. The destination id
  stream carries a flag bit (the MSB) that advances the value pointer at each new source
  (gas.h:322–345, partition.h:168–202). The values of q stay in L2.
- PageRank is compiled with `DENSE`: always PC mode, gather over all bins in index order
  (gas.h:384–425).
- A 2-level active list (partitions, then bins) keeps sparse iterations proportional to
  active edges (§3.1.3). An interleaved scatter-gather mode (ISG) gives asynchronous
  propagation for SSSP and CC (§3.3); it is off for PageRank and BFS.

**Order of summation (checked in code).** In DENSE mode, gather for partition q visits
the bins in ascending source-partition order (gas.h:392–394, `i = ptr`), and inside a bin
the entries are in ascending source order (writeDestIds iterates sources ascending,
partition.h:182–199). One thread owns q. So every destination receives its contributions
in ascending source id, whatever the thread count. **GPOP's PageRank is deterministic in
summation order.** It sums with one accumulator, not our 4 lanes.

**Memory (computed from the code, not measured).** Per edge, beside the CSR (4 B/edge u32
targets, u32 offsets unless `HUGE_EDGE`):
- `indUpdateBins` f32, `indDestIdBins` u32 and `sparseDestIdBins` u32 are each sized by
  the number of edges from p to q (pcp.h:181–199): 12 B/edge. The update bins are
  over-allocated: PC mode writes only one value per PNG entry. The sparse bins are not
  used by DENSE PageRank but are still allocated.
- The PNG: 4 B per entry, plus k × (k + 1) offsets.
- k² matrices of counters, pointers and flags (about 45 B per pair, an estimate).
For SNAP com-Friendster on this machine at 16 threads (k = 1,002 parts of 65,536 nodes;
PNG = 2,674,014,446 entries, our count, `counts/png-count.md`): CSR 14.7 GB + bins
43.3 GB + PNG 10.7 GB + matrices about 0.05 GB + per-node arrays about 1 GB ≈ **70 GB**
(arithmetic). That is more than this machine's 61 GB. So GPOP as written cannot run SNAP
Friendster here. The owner's earlier "57.8 GB" was a rough figure; this is the
arithmetic from the allocation sites. A lean form (update bins sized by the PNG, no sparse
bins, CSR freed after preprocessing) needs PNG ids 10.7 GB + values 10.7 GB + destination
ids 14.4 GB ≈ 36 GB (arithmetic).

**Results, with their conditions.**
- Machine M1: 2 × 18-core Xeon E5-2695 v4 (Broadwell), 36 threads, 256 KB L2 per core,
  45 MB L3 per socket, 1 TB DDR4, STREAM copy 55.1 GB/s (Table 1). M2: 2 × 8-core
  E5-2650 v2, 16 threads, 128 GB, 43.7 GB/s. The text says results use 36 threads on M1
  and 16 on M2 "unless stated", and does not say which machine Table 3 used. The Table 4
  caption names M2 for one missing Ligra row, so the L2-miss counts are at least partly
  from M2. **The machine of Table 3 is not certain.**
- Table 3, PageRank, 10 iterations, seconds: friend (68.35 M vertices, 2,568.14 M edges,
  Table 2: not the SNAP com-Friendster of 65.6 M / 3.61 B adjacencies) GPOP 8.05, Galois
  residual 28.7, Galois topological 33, Ligra 155; twitter (61.58 M / 1,468 M) GPOP 4.33,
  Galois 7.4, GraphMat 10.1, Ligra 29.9; sd1 (94.95 M / 1,937 M) GPOP 7.17.
  8.05 s / 10 iterations / 2,568 M edges = 3.19 G edges/s (arithmetic).
- Table 3 other kernels: GPOP is slower than Ligra on BFS for most graphs (no direction
  optimization), and uses Bellman-Ford and label-propagation CC. Its SSSP and CC wins are
  over weak Ligra variants; Galois delta-stepping wins on high-diameter uk.
- Table 4: L2 misses for PageRank on friend: GPOP 7.71 B, Galois 42.16 B, Ligra 35.18 B.
- Fig. 6: dual-mode communication gives 2–3× on PageRank and CC over source-centric only.
- §6.2.2: PageRank scales to 11.6× at 36 threads and "nearly saturates the bandwidth with
  about 20 threads".
- Third-party number (zhi-2024-corograph, Table 5): GPOP PageRank on Friendster with
  3,612 M edges (the SNAP edges, 125 M sparse ids) took 8.61 s at 16 threads and 7.66 s
  at 32 on a 2-socket Xeon Gold 6230R; the iteration count is inferred as 10, not stated.
- Not compared: GAP, GBBS, GraphIt, propagation blocking, PCPM. Preprocessing (PNG and
  bin construction) is outside the timer (pr.cpp:104–113 times only the iterations).
- Graph variant: friend in GPOP is not SNAP com-Friendster; it has 2.57 B directed edges
  (a directed crawl), so its time cannot be set against ours on 3.61 B adjacencies
  without saying so.

**Limits.**
- Theirs: speed bound by DRAM bandwidth for sequential access; partitions sized to L2.
- Ours:
  - memory of about 12–20 B per edge on top of the CSR (above); no budget, no chunking;
  - u32 everywhere; the PNG and bins are not compressed;
  - not a semi-external design: bins and the PNG live in RAM;
  - the PageRank formula is not S1, so a like-for-like run needs a patch;
  - preprocessing is not timed;
  - single accumulator per destination, not our 4-lane order.
- The gain depends on the aggregation factor. On SNAP Friendster in its input order the
  factor is poor: PNG/entries = 0.74 at 65,536-node parts and 0.50 at 262,144-node parts
  (our count). The twitter crawl in PCPM's Table 6 has 0.49 at 65,536 nodes.

**Takeaways for Everygraph.**
1. *A partition-centric PageRank is a physical strategy under our existing contract.*
   GPOP's gather adds contributions in ascending source order. Our pull adds them in
   ascending source order into 4 lanes chosen by list position (`pagerank.rs` `pull`:
   lane = position mod 4 for full quads, the tail into lane 0, then `(s0+s1)+(s2+s3)`).
   If the derived destination layout stores each entry's lane (2 bits, known at build
   time from the in-list position), gather can reproduce our bits exactly.
   - Where: #22 (m1-08), #47; a second strategy for `pagerank` beside pull.
   - Conditions: state ≫ L3 (Friendster-class); no gain where the state fits L3 (orkut,
     lj: our pull is level with GAP there).
   - Cost: a derived artifact (PNG source lists + destination local ids with lane bits)
     of roughly the size of a compressed CSR, built once; per-iteration value bins of
     4 B (f32) or 8 B (f64) per PNG entry, which can be cut into fixed source chunks to
     fit a budget without changing the order; 4 lanes per destination in cache (16 B per
     node for f32), which halves the partition width against GPOP's 4 B per node.
   - Risk: medium code; the artifact must be invalidated with the graph.
   - Licence: MIT; ideas only, no code copied.
   - Alternatives: propagation blocking (beamer-2017-propagation), CSR segmenting
     (zhang-2018-graphit), plain pull.
   - Cheapest falsifiable test: a lab prototype on SNAP Friendster at 16 threads,
     interleaved A/B against the product pull, f32 and f64, 10 iterations; partition
     widths 2^16 and 2^18; metric s/iteration and bit identity with the pull. Abandon if
     it is not at least 1.3× faster at the better width.
2. *The same layout is the m9-07 grid.* The PNG plus the destination lists are the
   adjacency cut into (source part, destination part) blocks. Read sequentially, with
   per-part state in cache, it is the fully external PageRank of the m9-07 design note.
   One artifact could serve both #22 (in RAM) and m9-07 (out of core). This is an
   inference; it needs its own design note.
3. *The cost model per partition is reusable.* GPOP's choice of SC or PC mode per part
   and per iteration from counted bytes (Eq. 1) is a model for a push/pull or
   sparse/dense choice for unique-answer kernels (BFS, WCC, SSSP). It never changes a
   result there.
4. *Do not copy the framework.* Its BFS, SSSP and CC algorithms are weaker than ours
   (Bellman-Ford, label propagation, no direction optimization). Only the PageRank
   layout matters.

**Safe claims and do-not-claim.**
- Safe: "GPOP's partition-centric PageRank sums each destination in ascending source
  order (code, gas.h:384–425), so it is deterministic in order."
- Safe: "GPOP reports 8.05 s for 10 f32 PageRank iterations on a 68.35 M-vertex,
  2.57 B-edge Friendster crawl, 3.6× faster than Galois there (Table 3)."
- Do not claim: "GPOP runs Friendster PageRank in 8 s" without the variant, the
  machine uncertainty and the f32/unnormalized formula; nor any ratio against our
  3.47 s/iteration (different graph variant, machine and precision).
- Do not claim: "GPOP needs 57.8 GB": the code's allocation sites give about 70 GB for
  SNAP Friendster at 16 threads (arithmetic), and a lean form about 36 GB.

**Citation leads.** PCPM (lakhotia-2018-pcpm); Azad & Buluç SpMSpV (IPDPS'17, ref. [3]);
Buono et al. SpMV for analytics (ICS'16, ref. [12]); PartitionedVC (out of core, ref.
[32]); Gluon (ref. [15], id memoization); later work by Lakhotia et al. (ReGraph? and
"Parallel Edge-Partitioned" PageRank follow-ups); citers of GPOP 2020–2026 (48 per
OpenAlex): to chase when the API budget returns.

**Decision proposed.** experiment. GPOP's PageRank layout is deterministic and the one
technique with a plausible 2–3× on Friendster-class graphs here (PCPM's 4.1× over its
pull on twitter; our pull moves about one cache line per entry). The memory cost and the
poor aggregation on SNAP Friendster are unknown in effect and must be measured.

## liu-2024-kcore-batched

```yaml
title: Parallel k-Core Decomposition with Batched Updates and Asynchronous Reads
authors: Quanquan C. Liu, Julian Shun, Igor Zablotchi
year: 2024
venue: PPoPP 2024
doi: 10.1145/3627535.3638508
arxiv: 2401.08015
record: s2:78d0e031294c5905e925b1831fa86f3eb1f773a4
local: /home/tux/graphlab/papers/kernels/2024-liu-kcore-batched.pdf sha256:1cdc9ab9f798fd1f973112dc825671097439dfed7c2211cf2c0506f28cf34449
read: partial
read_parts: [abstract, introduction, setup, result summaries] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: []
```

**Problem and contract.** (2+ε)-approximate dynamic k-core with linearizable concurrent reads.

**How it works.** Not covered at this read depth.

**Results, with their conditions.** 30 cores: read latency up to 4.05×10^5 lower than synchronous batch-dynamic; at most 3.21× slower than unsynchronized reads.

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** Not exact, not static.

**Safe claims and do-not-claim.** Not covered at this read depth.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** reject (scope); hand to r9-dynamic.

## liu-2025-kcore

```yaml
title: Parallel k-Core Decomposition: Theory and Practice
authors: Youzhe Liu, Xiaojun Dong, Yan Gu, Yihan Sun
year: 2025
venue: SIGMOD 2025 (PACMMOD 3(3))
doi: 10.1145/3725332
arxiv: 2502.08042
record: s2:1def502d3472de2eae4e26f2865f787790c2a74b
local: /home/tux/graphlab/sota-2026-11-26/papers/kernels/2502.08042.pdf sha256:e2c10af29475e737f667d60c0e64cec2d6288389e4cccdf91c174afd847dd536
code: https://github.com/ucrparlay/Parallel-KCore @ b4966c8ffc48f6e0de8c6a50ffb626af37a91bb8 (NO licence: read only)
read: full
read_parts: [§1–8, Alg. 1–5, Tables 2–3, Figs. 5–15; KCore/kcore.h:24–135, sampler.h, hashbag.h:25–50] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [wang-2023-scc]
cited_by: [jiang-2026-toggletree]
```

**Problem and contract.** Not covered at this read depth.

**How it works.** Online peeling with an active set; sampling for vertices of degree > 2000 (samples by hash32(u·n+v), deterministic per edge; Las Vegas restart, never observed); VGC queue of 128; hierarchical buckets when average degree > 16.

**Results, with their conditions.** 4 × Xeon Gold 6252, 192 hyper-threads, mean of 5. Orkut (Table 2): 0.526 s; Julienne 1.23, ParK 1.38, PKC 0.810. Table 3 on orkut: Plain 0.528, Sample+HBS 0.474, all techniques 0.526: at most about 10% on orkut. Big wins elsewhere: TW sampling 2.6×, CW 4.3×, GRID VGC 31×. Our official orkut row: ours 0.572 vs Parallel-KCore 0.455 (R).

**Limits.** In RAM, random access each subround; orkut needs 5,667 subrounds (a streamed peel would need thousands of passes). Memory from the code: 14 bucket hash bags + 1, each ≥ 2n u32 slots, ≥ 120 B per node plus about 22 B (inference).

**Takeaways for Everygraph.** On orkut our gap is not in VGC or sampling (their Table 3); look at frontier and bucket structures (jiang-2026-toggletree). Their memory is far above our O(n) budget spirit; our implementation's 1.04 GiB anon peak vs Parallel-KCore's 2.40 on orkut (exploratory) shows the difference.

**Safe claims and do-not-claim.** Safe: "after Liu et al. SIGMOD'25." Do not say we use their code; do not quote the 315× (vs ParK on a dense graph).

**Citation leads.** Not covered at this read depth.

**Decision proposed.** monitor (followed); experiment: a cheaper frontier structure.

## luo-2026-fastscc

```yaml
title: "Fast-SCC: A Fast Parallel Strong Connectivity Component Algorithm via Identifying Fake-link Subgraphs"
authors: Huizhang Luo, Xiaoyang Hu, Huizhao Feng
year: 2026
venue: SSRN preprint (not peer reviewed)
doi: 10.2139/ssrn.6277055
record: crossref:10.2139/ssrn.6277055
fulltext: owner download (SSRN), 2026-11-30
local: /home/tux/graphlab/papers/r2-kernels/2026-luo-fastscc.pdf sha256:9e6cbc1bca8b2d7d1fadf96e3dd79bb9624e82a2316e719f31cc0ef853d8d44e
code: https://github.com/FengHuizhao/Fast-SCC (MIT; README read, code not read)
read: full
read_parts: [§1–5, Algs. 1–4, Tables 1–3, Figs. 1–10]
retrieved: 2026-11-30
area: r2-kernels
cites: [wang-2023-scc]
cited_by: []
```

**Problem and contract.** SCCs of a directed graph; a modification of GBBS-VGC (the
VGC SCC of wang-2023-scc, in PASGAL). Same unique answer.

**How it works.** Two changes to the batched multi-pivot reachability:
- **Fake-link edges.** When a search meets an edge into an already-detected SCC, the
  edge is swapped to the end of the vertex's list and a per-vertex `scope` shrinks
  (Alg. 3), so later batches never read it again. A vertex whose scope becomes empty
  is a trivial SCC. This **rewrites the adjacency array in place**.
- **Pivot selection** skips detected and trivial vertices instead of taking a fixed
  slice of the degree order (Alg. 4), which cuts the number of batches 1.08–2.4×
  (Fig. 10). §3.2 also mentions a "scoring function" for pivots that Alg. 4 does not
  contain.

**Results, with their conditions.** Intel Core i9-14900K (the paper says 32 cores and 32
threads; the part has 24 cores and 32 threads), 125 GB, gcc 9.5, mean of 10 runs, load
and output excluded. 10 graphs: LiveJournal, seven k-NN graphs (HH5 to GL20, 10–498 M
edges), two lattices. Table 3 (seconds, Fast-SCC vs GBBS-VGC): GL10 2.306 vs 3.018, GL20
3.198 vs 4.666, LJ 0.051 vs 0.047, SQR 0.170 vs 0.164. Geomean over GBBS-VGC 1.10×
(up to 1.45×); the abstract gives 3.42× over GBBS, §1 and Fig. 7 give 3.89×. Multistep
wins on LJ.

**Limits.** Preprint; one desktop CPU; no social or web graph besides LJ; in-place edge
swaps need a writable private copy of the adjacency.

**Takeaways for Everygraph.** No change: 1.10× over the PASGAL code we already treat as
the reference, at the cost of a mutable adjacency (our lists are read-only and may be
memory-mapped). The pivot-skip rule (skip detected and trivial vertices) is free and
worth copying if we build a batched SCC; it needs only a bitmap.

**Safe claims and do-not-claim.** Safe: "Fast-SCC was 1.10× faster than GBBS-VGC in
geomean on 10 graphs, mostly k-NN graphs, on one desktop CPU (preprint)." Do not cite
3.42× or 3.89× as a frontier gain: that is over plain GBBS.

**Citation leads.** iSpan; Multistep; PASGAL SCC.

**Decision proposed.** reject (not a frontier); note the pivot-skip rule for m3-20.

## mcsherry-2005-uniform

```yaml
title: A Uniform Approach to Accelerated PageRank Computation
authors: Frank McSherry
year: 2005
venue: WWW 2005, 575–582
doi: 10.1145/1060745.1060829
record: crossref:10.1145/1060745.1060829
fulltext: owner download (ACM DL), 2026-11-30
local: /home/tux/graphlab/papers/r2-kernels/2005-mcsherry-uniform.pdf sha256:5ba840fe3ee974492d58821a602200fd3a7222016b49936e5ac6de642e567be5
read: full
read_parts: [§1–4, Appendix A (Theorems 1–2 and proofs), Figs. 1–8]
retrieved: 2026-11-30
area: r2-kernels
cites: [arasu-2002-pagerank, kamvar-2004-adaptive, kamvar-2003-extrapolation]
cited_by: [vandierendonck-2020-graptor]
```

**Problem and contract.** PageRank as x = Ax + d, solved by pushing residuals: keep
y = Ax − x + d; any update z with each z_u between 0 and y_u reduces ‖y‖₁ by at least
Σ r_u|z_u| (Theorem 2), and ‖Px − x‖₁ ≤ 2‖y‖₁ (Theorem 1). The schedule of updates is
free; the limit is the same.

**How it works.** Choices of z: sequential updates (Gauss–Seidel by source, pushing
along out-edges in file order); reiteration inside host groups before moving on;
selective updates (push only u with |r_u y_u|/deg_u above the average); incremental
restart after edge changes via y_B = y_A + (B − A)x; asynchronous distributed pushes.

**Results, with their conditions.** One machine, 2002 crawl of 34 M pages and about
800 M edges, ordered by host then crawl order; cost counted in edge passes, not time.
Sequential updates: about 2× fewer passes than power iteration in crawl order, 3× in
reverse crawl order (80% of edges point backwards in crawl order) (Fig. 1). Host-group
reiteration 2× and 3× gives a further 2× and 3× in passes; measured time for 2× and 3×
reiteration was about 1.25× and 1.5× of one pass (§3.2). Selective updates and the
incremental case gain more in passes (Figs. 5–8).

**Limits.** Single-threaded, sequential order; time barely measured; one web graph with
a host structure.

**Takeaways for Everygraph.** Confirms T10 and its condition: a fixed-order Gauss–Seidel
sweep gains about 2× in passes, and block reiteration gains only where blocks hold most
edges (hosts in web graphs; our count shows social graphs in input order keep 0.35% of
entries inside 65,536-node blocks, `counts/gs-count.md`). The residual-push form is the
basis of delta PageRank in r9-dynamic (incremental restart); no new r2 takeaway.

**Safe claims and do-not-claim.** Safe: "sequential (Gauss–Seidel-like) residual
updates needed about 2–3× fewer edge passes than power iteration on a host-ordered web
crawl (McSherry 2005, Fig. 1)." Do not claim a time gain for parallel or social graphs.

**Citation leads.** Arasu et al. 2002; Kamvar et al. (block structure, adaptive);
Chien et al. (link evolution); later delta-PageRank systems (Maiter, GraphBolt).

**Decision proposed.** none (supports T10; route the incremental part to r9).

## meyer-1998-delta-stepping

```yaml
title: Δ-Stepping: A Parallel Single Source Shortest Path Algorithm (ESA'98); journal: Δ-stepping: a parallelizable shortest path algorithm (J. Algorithms 49(1), 2003)
authors: Ulrich Meyer, Peter Sanders
year: 1998 (journal 2003)
venue: ESA 1998, LNCS 1461; Journal of Algorithms 49(1):114–152, 2003
doi: 10.1007/3-540-68530-8_33 (journal 10.1016/S0196-6774(03)00076-2)
record: crossref:10.1007/3-540-68530-8_33
fulltext: https://ae.iti.kit.edu/documents/people/sanders/papers/wmain.pdf (author copy, ESA); journal: owner download, 2026-11-30
local: /home/tux/graphlab/papers/r2-kernels/1998-meyer-deltastepping-esa.pdf sha256:f83f7052b2d714236e3c52817a4ad233364dd00f01954704ee7074bb970a1f99; /home/tux/graphlab/papers/r2-kernels/2000-meyer-sssp-arbitrary.pdf sha256:4aaa0d7fbdab300872f1cb5ed6a9a8103572e25eef43adc2d8941b4864402ef7; /home/tux/graphlab/papers/r2-kernels/2003-meyer-deltastepping-jalg.pdf sha256:ee1312e0478be6b215f8dac99c82e9aa2299c4c002a810439a884c42ec5bafb8
read: full
read_parts: [ESA'98 §1–7, Fig. 1; Euro-Par'00 §4 (delegated, earlier round); journal §1–2, §6–7, §9–10 read in full, §3–5 and §8 (proofs, PRAM load balancing, distributed memory) read for statements only]
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: [dong-2021-rho-stepping, zhang-2020-ordered-graphit, nguyen-2013-galois]
```

**Problem and contract.** SSSP with non-negative weights, work-efficient and parallel for
a large class of graphs.

**How it works.** Buckets of width Δ; a phase removes the whole first non-empty bucket
and relaxes its light edges (w ≤ Δ); nodes may re-enter the bucket; heavy edges are
relaxed once when the bucket stays empty (Fig. 1). Cyclic reuse needs only
⌈max w / Δ⌉ + 1 buckets. Relaxations inside a phase may run in any order if each is
atomic.

**Results, with their conditions.**
- Analysis: sequential work O(n + m + n_Δ + m_Δ + L/Δ), where n_Δ, m_Δ count node pairs
  joined by paths of weight ≤ Δ; with uniform random weights and Δ = Θ(1/d) this is
  O(n + m + d·L) on average (§ 1.2).
- **No fixed Δ is good for every graph** (§ 2.1, Fig. 2): an O(n)-edge input forces
  either Ω(n) phases or Θ(n^1.5) operations.
- Choosing Δ for arbitrary weights (§ 7): double Δ from the smallest weight until the
  work of exploring Δ-paths exceeds α(n + m); with adjacency lists **blocked by weight
  class** [2^j·Δ0, 2^(j+1)·Δ0), this costs O(n + m) in total (Theorem 20).
- Shortcuts (§ 6): add an edge for every shortest path of weight ≤ Δ; then each bucket
  needs O(1) phases.
- Experiments (§ 9): random graphs, Δ = 4/d: never more than 5 ln n phases and at most
  0.25 n re-insertions (10^3–10^6 nodes). Intel Paragon, 16 PEs, n = 2^19, d = 3: speed-up
  9.2 over sequential Δ-stepping, which was 3.1× faster than an optimized Dijkstra
  (d = 32: 7.5 and 1.8×). **Footnote 12: that implementation did not split light and
  heavy edges.** Deleting a fraction of the queue per phase worked as well on random
  graphs; on road maps up to 157,457 nodes, |R| = Θ(|Q|^(3/4)) gave 1,178 phases and at
  most 0.2 n re-insertions.

**Limits.** Average-case theory under random weights; the experiments are small and from
1998–2003 hardware; the light/heavy split was not measured.

**Takeaways for Everygraph.**
- **Corrected:** the earlier version of this card said the light/heavy split "saves work
  if our kernel lacks it". The journal's own implementation did without it (footnote 12),
  and no measurement in this paper shows its gain. Our `sssp.rs` (Δ*-stepping with bucket
  fusion) has no split; treat the split as an untested arm of P7, not as a known gain.
- If the split is tried, Theorem 20's layout (adjacency blocked by weight class, powers
  of two of the smallest weight) gives it for every Δ = 2^k·Δ0 without a split index per
  node. Cost: one sort of each list by weight class at build time.
- Supports T9: a fixed Δ is fragile by construction (§ 2.1, Fig. 2), which is why the
  data-only default (AdaMW's median weight / mean degree, in `sssp.rs`) and natural-weight
  benchmarks matter. The paper's own remedy (doubling Δ while counting Δ-path work) is a
  second data-only rule P7 could compare.
- Cite this as the source of Δ-stepping and of ρ-stepping's idea (§ 9, delete a fraction
  of the queue).

**Safe claims and do-not-claim.** Safe: "for random weights and Δ = Θ(1/d), Δ-stepping
does linear average work (Meyer and Sanders 2003)"; "no single Δ is good for all graphs
(§ 2.1)". Do not claim a measured gain for the light/heavy split from this paper.

**Citation leads.** Δ*-stepping and ρ-stepping (Dong et al. SPAA'21); GraphIt bucket
fusion; Meyer 2001/2003 linear average-time SSSP with bucket splitting; Wasp (2025).

**Decision proposed.** monitor; P7 may add the light/heavy split and the doubling rule as
arms.

## montresor-2013-distkcore

```yaml
title: Distributed k-Core Decomposition
authors: Alberto Montresor, Francesco De Pellegrini, Daniele Miorandi
year: 2013
venue: IEEE TPDS 24(2) (PODC'11 brief)
doi: 10.1109/TPDS.2012.124
arxiv: 1103.5320
record: crossref:10.1109/tpds.2012.124
fulltext: https://arxiv.org/pdf/1103.5320 (6-page version; the TPDS version is paywalled)
local: /home/tux/graphlab/papers/r2-kernels/2013-montresor-distkcore.pdf sha256:e2c4adf2039e10a0c465f9d0d34ef4df08a3f34e84d94b8690936ca22f6c784c
read: full
read_parts: [arXiv version: §1–5, Theorems 1–5, Corollaries 1–2, Tables 1–2, Figs. 3–4] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: [wen-2016-semicore, khaouid-2015-kcore-pc]
```

**Problem and contract.** Not covered at this read depth.

**How it works.** Each node starts at its degree and recomputes the locality bound from neighbour estimates; estimates only decrease and stay ≥ the true core number.

**Results, with their conditions.** Rounds ≤ 1 + Σ(d(u) − k(u)) and ≤ N − K + 1, tight (a hub-plus-path graph needs N − 1 rounds). PeerSim, random order, 50 runs (Table 1): web-BerkStan 294–322 rounds, roadNet-TX 94–103, wiki-Talk 30–33.

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** Convergence proof and worst-case pass bound for the streamed k-core: never cap passes for an exact result; test the fixpoint.

**Safe claims and do-not-claim.** Safe: "converges to exact core numbers; worst case O(N) passes." Do not claim "tens of passes always".

**Citation leads.** Not covered at this read depth.

**Decision proposed.** adopt as the theory reference for m3-03.

## mukkara-2018-hats

```yaml
title: Exploiting Locality in Graph Analytics through Hardware-Accelerated Traversal Scheduling (HATS)
authors: Anurag Mukkara, Nathan Beckmann, Maleen Abeydeera, Xiaosong Ma, Daniel Sanchez
year: 2018
venue: MICRO 2018
doi: 10.1109/MICRO.2018.00010
record: crossref:10.1109/MICRO.2018.00010
local: /home/tux/graphlab/papers/r2-kernels/2018-mukkara-hats.pdf sha256:53ad9ef85f8cf218faa356169fecf4cc051478da16648c3e35eadf6325b47d7d
read: partial
read_parts: [introduction, Fig. 2] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: []
```

**Problem and contract.** Not covered at this read depth.

**How it works.** Not covered at this read depth.

**Results, with their conditions.** Simulated 16 cores; bounded DFS order in software does not help (Fig. 2).

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** Hardware; no lever.

**Safe claims and do-not-claim.** Not covered at this read depth.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** reject (hardware).

## nguyen-2013-galois

```yaml
title: A Lightweight Infrastructure for Graph Analytics
authors: Donald Nguyen, Andrew Lenharth, Keshav Pingali
year: 2013
venue: SOSP 2013
doi: 10.1145/2517349.2522739
record: crossref:10.1145/2517349.2522739
local: /home/tux/graphlab/papers/kernels/2013-nguyen-galois-sosp.pdf sha256:5a7410e7056807b9b589ea07addb4c2691c2b61998067698b05291e51583708f
read: partial
read_parts: [§2, §4.1–4.2, §5.1–5.4, Figs. 4–6, 9–10; §3, §4.3, §5.5 skimmed] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [meyer-1998-delta-stepping]
cited_by: []
```

**Problem and contract.** Not covered at this read depth.

**How it works.** OBIM soft-priority scheduler: one bag per priority floor(d/Δ), per-core chunks of 8–64 tasks, a global map as a log with lazy caches, back-scan prevention; about 140 instructions per SSSP task.

**Results, with their conditions.** 4 × 10-core E7-4860, 40 threads (Fig. 10): SSSP rmat24 1.9 s, twitter50 8.6 s, road 0.6 s; Ligra 2.3 / 17.8 / 219.4 s. Without back-scan prevention speed-up ≤ 2.5, with it about 12.

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** Historical context: the asynchronous Δ baseline later work measures against; nondeterministic in work, not in distances.

**Safe claims and do-not-claim.** Not covered at this read depth.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** monitor.

## nguyen-2014-detgalois

```yaml
title: Deterministic Galois: On-demand, Portable and Parameterless
authors: Donald Nguyen, Andrew Lenharth, Keshav Pingali
year: 2014
venue: ASPLOS 2014
doi: 10.1145/2541940.2541964
record: crossref:10.1145/2541940.2541964
local: /home/tux/graphlab/papers/kernels/2014-nguyen-deterministic-galois.pdf sha256:29e27d31fc59b359dfea8becd52881783bd0e5afa01dcdda7f182a8b8efe3d3a
read: partial
read_parts: [§1–2, §4–5, Figs. 4–8; §3 skimmed] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [blelloch-2012-internaldet]
cited_by: []
```

**Problem and contract.** Not covered at this read depth.

**How it works.** Deterministic interference-graph scheduling of Galois programs; output independent of threads and tuning ("portable, parameterless").

**Results, with their conditions.** 4 × E7-4860 and others, at maximum threads: nondeterministic Galois a median 4.2× faster than deterministic Galois and 2.4× faster than handwritten deterministic PBBS; CoreDet median 3.7× slowdown; BFS 1,700 rounds vs PBBS 11 (Fig. 4).

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** Generic deterministic scheduling costs 2.4–4.2×: keep per-kernel structural determinism (min-root, write-min, fixed lanes), not a deterministic runtime. "Parameterless" is our rule that budget and chunking must not change the output.

**Safe claims and do-not-claim.** Safe: "generic determinism can cost 2–4× for fine-grain irregular codes." Do not cite it against kernels with structural determinism.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** adopt as counter-evidence in the determinism ADR.

## pellegrina-2021-silvan

```yaml
title: SILVAN: Estimating Betweenness Centralities with Progressive Sampling and Non-uniform Rademacher Bounds
authors: Leonardo Pellegrina, Fabio Vandin
year: 2021 (arXiv); 2024 (TKDD)
venue: ACM TKDD 2024
doi: 10.1145/3628601
arxiv: 2106.03462
record: crossref:10.1145/3628601
local: /home/tux/graphlab/papers/approx-rust/2021-pellegrina-silvan.pdf sha256:bb2468c8950e79a2716b2937395960df58dcf767b05b9cb9c9ac9e19d2df0b97
code: https://github.com/VandinLab/SILVAN @ 25d37a836a0c16d4be93f2735ba4a046f6b0cb8a (Apache-2.0)
read: full
read_parts: [§1–2, §4.2–4.4, §5.1–5.2, Table 1, Figs. 1–3, 5; Probabilistic.cpp, Sp_sampler.cpp, Rand_gen.cpp; proofs skimmed] (delegated to a helper)
retrieved: 2026-11-30
area: r2-kernels
cites: [borassi-2016-kadabra, cousins-2021-bavarian, brandes-2001-betweenness]
cited_by: []
```

**Problem and contract.** Not covered at this read depth.

**How it works.** c-MCERA (c = 25) with empirical peeling by variance; schedule m_i = 1.2·m_{i−1}; a top-k mode with a relative guarantee.

**Results, with their conditions.** 64-core Xeon, δ = 0.05, 18 graphs (largest 437 M edges): ≥ 20% fewer samples than KADABRA, under half on 14 of 18; under 17 min on every graph.

**Limits.** Baseline is the original KADABRA code; not deterministic; dense int64 Rademacher sums: about 200 B per node (13 GB on Friendster, not the 6.6 GB of #52).

**Takeaways for Everygraph.** Adopt the bounds and schedule with integer estimators, signs keyed by (seed, sample, trial), sparse or i32 sums, stop tests only at m_i.

**Safe claims and do-not-claim.** Not covered at this read depth.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** adopt the statistics; experiment with the estimator.

## postnikova-2022-smq

```yaml
title: Multi-Queues Can Be State-of-the-Art Priority Schedulers
authors: Anastasiia Postnikova, Nikita Koval, Giorgi Nadiradze, Dan Alistarh
year: 2022
venue: PPoPP 2022
doi: 10.1145/3503221.3508432
arxiv: 2109.00657
record: crossref:10.1145/3503221.3508432
local: /home/tux/graphlab/papers/r2-kernels/2022-postnikova-multiqueues-schedulers.pdf sha256:137b1c54d0ae7ca841dbb4b8f8e2b7420351ef74a2b46e415828cdd7d6a3fa3f
read: partial
read_parts: [§1–2, §5–6, App. B Tables 2–4; proofs skimmed] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [rihani-2015-multiqueues, nguyen-2013-galois]
cited_by: []
```

**Problem and contract.** Not covered at this read depth.

**How it works.** Stealing MultiQueue: one local heap per thread, steal with probability psteal from a random queue's buffer; batching.

**Results, with their conditions.** 2 × EPYC 7702 and 4 × Xeon 5218, Galois SSSP and BFS: top throughput in 10 of 12 benchmarks, up to 1.84× over OBIM/PMOD, mostly less wasted work.

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** Relevant only to an asynchronous SSSP.

**Safe claims and do-not-claim.** Not covered at this read depth.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** monitor.

## prpack-2022

```yaml
title: PRPACK (code)
authors: David Kurokawa, Chen Greif, David Gleich
year: 2022 (commit read)
venue: software
record: none (software)
code: https://github.com/dgleich/prpack @ 8462aa4161c8c1390455e48046f2ff52c9493cde (no licence file; igraph ships a copy)
read: code
read_parts: [prpack_solver.cpp, prpack_solver_sccgs.cpp] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: []
```

**Problem and contract.** Not covered at this read depth.

**How it works.** Default method on graphs of 128+ vertices is "sccgs": strongly connected components in topological order, Gauss–Seidel inside each until its share of the tolerance is met, then normalize. SCCs above 512 vertices use a racy parallel in-place OpenMP loop (nondeterministic). "gserr" starts from 0 and uses 1 − Σx as a strict L1 error bound.

**Results, with their conditions.** Not covered at this read depth.

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** Solving SCCs in topological order makes the acyclic part exact in one sweep: useful for web, citation and DAG-heavy graphs, little for social graphs with one giant SCC. Per-SCC loops re-read edges, so out of core it is not one sequential pass per iteration. This is also why igraph's PageRank is not "20 iterations" (lab/m3-12-reference-runs README).

**Safe claims and do-not-claim.** Not covered at this read depth.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** monitor; no code reuse (no licence).

## rihani-2015-multiqueues

```yaml
title: MultiQueues: Simple Relaxed Concurrent Priority Queues
authors: Hamza Rihani, Peter Sanders, Roman Dementiev
year: 2015
venue: SPAA 2015 (brief announcement); arXiv full
doi: 10.1145/2755573.2755616
arxiv: 1411.1209
record: crossref:10.1145/2755573.2755616
local: /home/tux/graphlab/papers/r2-kernels/2015-rihani-multiqueues.pdf sha256:955a7bbebe03b2b7d2f5756b3c457a0e579f0353b095b973ac2be07e7921dfa1
read: full
read_parts: [§1–7, App. A–B, Table 1, Figs. 1–9] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: [williams-2021-engineering-multiqueues, postnikova-2022-smq, zhang-2024-mbq, dantonio-2025-adamw]
```

**Problem and contract.** Not covered at this read depth.

**How it works.** c·p locked 8-ary heaps; insert into a random queue; deleteMin compares two random queues; expected rank error about c·p/2.

**Results, with their conditions.** 2 × 14-core Haswell, 56 HT: up to 1.9× (c = 2) and 2.5× (c = 4) SprayList's throughput. No SSSP experiment.

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** Background for an asynchronous SSSP option; not deterministic in work.

**Safe claims and do-not-claim.** Not covered at this read depth.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** monitor.

## sahu-2024-dynfrontier

```yaml
title: An Incrementally Expanding Approach for Updating PageRank on Dynamic Graphs (arXiv 2401.03256, Dynamic Frontier) and its DF* companion (arXiv 2401.15870)
authors: Subhajit Sahu (2401.03256, per the arXiv API); the companion paper not re-checked
year: 2024
venue: arXiv 2401.03256 v3; arXiv 2401.15870 v2
arxiv: 2401.03256; 2401.15870
record: arxiv:2401.03256; arxiv:2401.15870
local: /home/tux/graphlab/papers/r2-kernels/2024-sahu-dynfrontier.pdf sha256:68b9c6c98aea5a4a92c22d1066227bba1d3117ee616ce4d508d2657e17d5cb22; /home/tux/graphlab/papers/r2-kernels/2024-sahu-dfstar.pdf sha256:764ac5c7f34f89ae4e11af03fea1ea91556f01a48fb9d5fc623be19a61c810a3
read: partial
read_parts: [abstracts, method, tolerance sections] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: []
```

**Problem and contract.** Not covered at this read depth.

**How it works.** After a batch of edge changes, process only affected vertices; frontier tolerances; pruning; asynchronous single rank vector.

**Results, with their conditions.** EPYC 7742, 64 cores, L∞ tolerance 1e-10: 7.8× over a static recompute for batches of 1e-7·|E| to 1e-3·|E|.

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** Only for incremental recompute (r9-dynamic). The deterministic part is the warm start from a previous result.

**Safe claims and do-not-claim.** Not covered at this read depth.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** monitor (hand to r9-dynamic).

## shun-2013-ligra

```yaml
title: Ligra: A Lightweight Graph Processing Framework for Shared Memory
authors: Julian Shun, Guy E. Blelloch
year: 2013
venue: PPoPP 2013
doi: 10.1145/2442516.2442530
record: openalex:W2000041758
local: /home/tux/graphlab/papers/kernels/2013-shun-ligra.pdf sha256:68a7f17865e8c06c06cd1ce20662a25fa664d8cba082f8bd8604386ff1a4ecc7
code: https://github.com/jshun/ligra @ 8763202ef09ebf8c5f7d7787cf72f3ca55efbe4c (MIT)
read: full
read_parts: [§1–7, Tables 1–2; ligra/ligra.h:236–272, vertexSubset.h, vertex.h:13–29, apps/BFS.C:26–56] (delegated to a helper of the frameworks reader; the ligra.h threshold re-checked by the area author)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: []
```

**Problem and contract.** A minimal shared-memory framework: edgeMap and vertexMap over vertexSubsets.

**How it works.** A vertexSubset is sparse (id array) or dense (bool[n]); edgeMap goes dense when |U| + Σdeg > m/20 (ligra.h:238, 261); dense mode pulls with a sequential early-exit inner loop.

**Results, with their conditions.** 4 × 10-core E7-8870, 80 threads. Twitter: BFS 0.321 s; one PageRank iteration 2.91 s.

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** Memory (32-bit default): symmetric 4 B per adjacency + 16 B per node. Determinism: sparse rounds race; dense rounds pick the first frontier in-neighbour. One file per algorithm (`apps/X.C` with `Compute`): see Extensibility in synthesis.md.

**Safe claims and do-not-claim.** Safe: the edgeMap threshold and API. Do not use its 2013 times as a frontier.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** monitor; experiment: write-min parent in sparse rounds (same test as beamer-2015-gap).

## shun-2013-priorityupdate

```yaml
title: Reducing Contention Through Priority Updates
authors: Julian Shun, Guy E. Blelloch, Jeremy T. Fineman, Phillip B. Gibbons
year: 2013
venue: SPAA 2013 (a PPoPP'13 poster also exists)
doi: SPAA DOI not verified; poster 10.1145/2517327.2442554; book chapter 10.1145/3018787.3018794
record: crossref:10.1145/2517327.2442554 (poster)
local: /home/tux/graphlab/papers/kernels/2013-shun-priority-update.pdf sha256:12b6f71c9e219cb9c979441fe2c67d582ac311cba63b9c33a7e5cbfd07c087a8
read: full
read_parts: [§1, 3.1, 4, 5, Figs. 1–3, 7–9, Table 2a–d; §3.2 skimmed] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [blelloch-2012-internaldet]
cited_by: []
```

**Problem and contract.** Not covered at this read depth.

**How it works.** Priority update (write-with-min): read, compare, CAS only if better; it commutes, so it is deterministic.

**Results, with their conditions.** 4 × Nehalem-EX (40 cores, 80 hyper-threads): under high sharing about 100× faster than plain write, fetch-and-add or CAS (Fig. 3). BFS (Table 2a), priority update vs test-and-set: 3D grid 0.307 vs 0.25 s; random-local 0.247 vs 0.16; rMat 0.306 vs 0.211; 4-comb 0.08 vs 0.066; exponential 0.199 vs 0.097 (1.2–2.05×). Plain-write BFS on 4-comb 0.954 s.

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** Our top-down parent must read, test, then CAS-min. Expect at most 2× against nondeterministic test-and-set, and only in top-down rounds. Test: a write-min vs store microbenchmark on 8 hot locations at 16 threads.

**Safe claims and do-not-claim.** Not covered at this read depth.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** adopt (check that our code reads before it CASes).

## shun-2014-phasehash

```yaml
title: Phase-Concurrent Hash Tables for Determinism
authors: Julian Shun, Guy E. Blelloch
year: 2014
venue: SPAA 2014
doi: 10.1145/2612669.2612687
record: crossref:10.1145/2612669.2612687
local: /home/tux/graphlab/papers/kernels/2014-shun-phase-concurrent-hash.pdf sha256:0465bcb58dd4ea6a23f0356c628ff58de849b545905e990077e53f3eca0a2b6c
read: partial
read_parts: [abstract, introduction, related work] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [blelloch-2012-internaldet]
cited_by: [wang-2023-scc]
```

**Problem and contract.** Not covered at this read depth.

**How it works.** History-independent linear probing with separate insert, delete and find phases.

**Results, with their conditions.** 40 cores: 1.3–4.1× faster than hopscotch and chained tables; deterministic only slightly slower.

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** Used by BGSS for reachability pairs; a deterministic state gives a deterministic iteration order.

**Safe claims and do-not-claim.** Not covered at this read depth.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** monitor.

## shun-2015-ligraplus

```yaml
title: Smaller and Faster: Parallel Processing of Compressed Graphs with Ligra+
authors: Julian Shun, Laxman Dhulipala, Guy E. Blelloch
year: 2015
venue: DCC 2015
doi: 10.1109/DCC.2015.8
record: openalex:W1543897857
local: /home/tux/graphlab/papers/kernels/2015-shun-ligraplus.pdf sha256:380088279207bfbb7d60a25ee2c332938a84799f148f0a6127e44f53c9c526c4
code: ligra @ 8763202 (byte.h, byteRLE.h, nibble.h, byte-pd.h) (MIT)
read: full
read_parts: [all; Figs. 5–7 bar values illegible] (delegated to a helper)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: []
```

**Problem and contract.** Not covered at this read depth.

**How it works.** Gap codecs: byte, nibble, byte-RLE; "-pd" variants with restart points every T = 1000 entries for parallel decode of long lists.

**Results, with their conditions.** com-Orkut (Table 1): Ligra 950 MB, byte 440, RLE 466, nibble 421 (about 15 bits per edge). On average 8–14% faster than raw at 40 cores with hyper-threading; up to 13% slower on one thread.

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** Our container spec says no list is ever split (eg-adjacency.md:213). Restart points would allow parallel decode of hub lists at one offset per T entries. Test first: the share of serial hub decode in top-down BFS on twitter-sym (shared with r5).

**Safe claims and do-not-claim.** Do not claim compression is faster in general: BYO (2024) measured it slower on a 64-core machine.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** experiment, narrow (restart points only); the rest is decided by ADR 0004.

## shun-2015-triangles

```yaml
title: Multicore Triangle Computations Without Tuning
authors: Julian Shun, Kanat Tangwongsan
year: 2015
venue: ICDE 2015
doi: 10.1109/ICDE.2015.7113280
record: crossref:10.1109/ICDE.2015.7113280
local: /home/tux/graphlab/papers/kernels/2015-shun-triangles.pdf sha256:835b55f1edcc249c108a67f2069607c4b8c1ae043db3854f2c9a5f83debf2a7b
read: full
read_parts: [§I–IX, Tables I–VI, Figs. 3–5] (delegated to the triangles reader)
retrieved: 2026-11-30
area: r2-kernels
cites: [hu-2013-mgt]
cited_by: [koohi-2022-lotus, jamshidi-2020-peregrine, chen-2021-sandslash, besta-2021-graphminesuite]
```

**Problem and contract.** Exact global, local and directed triangle counts, clustering coefficients and transitivity in RAM; an approximate colouring variant.

**How it works.** Rank by degree (ties by id); A⁺(v) = higher-ranked neighbours; for each v and w ∈ A⁺(v) add |A⁺(v) ∩ A⁺(w)|. TC-Merge O(E^{3/2}) work and O(E + E^{3/2}/B) cache misses; TC-Hash O(αE) work but O(αE) misses. Local counts by atomic adds.

**Results, with their conditions.** 4 × E7-8870 (40 cores, 80 HT), median of 3, ranking included (Table III): orkut 1.92 s, com-LJ 0.389, Twitter 55.9, Yahoo (6.4 B) 77.7. Merge beats hash 1.3–2.5× at all thread counts (same work, 1.6× the L3 misses for hash, Table V). Table II counts: com-LJ 177,820,130, orkut 627,584,181 triangles.

**Limits.** In RAM with both directions; GAP and GBBS not compared; 2015 hardware.

**Takeaways for Everygraph.** The published basis of #51's forward + merge design. Integer counts make atomic adds order-free; coefficients are computed per node from integers. Table II verifies #51's acceptance counts for lj and orkut (our official validation also has orkut 627,584,181).

**Safe claims and do-not-claim.** Safe: "merge-based forward counting ran orkut in 1.92 s on 40 cores (2015)." Not a ratio against our times.

**Citation leads.** Latapy 2008; Ortmann–Brandes 2014; Pagh–Silvestri PODS'14.

**Decision proposed.** adopt as the in-RAM design of #51.

## sun-2017-graphgrind

```yaml
title: GraphGrind: Addressing Load Imbalance of Graph Partitioning (ICS'17) and Accelerating Graph Analytics by Utilising the Memory Locality of Graph Partitioning (ICPP'17)
authors: Jiawen Sun, Hans Vandierendonck, Dimitrios S. Nikolopoulos
year: 2017
venue: ICS 2017; ICPP 2017
doi: 10.1145/3079079.3079097; 10.1109/ICPP.2017.27
record: crossref:10.1145/3079079.3079097
fulltext: https://pureadmin.qub.ac.uk/ws/files/132632845/postprint_ics.pdf; https://pureadmin.qub.ac.uk/ws/files/132633020/postprint_icpp.pdf
local: /home/tux/graphlab/papers/r2-kernels/2017-sun-graphgrind.pdf sha256:3c9b554551f5dc41981a0aca29570598470d115fb16c3ed62a3bdfecb94512e5; /home/tux/graphlab/papers/r2-kernels/2017-sun-locality.pdf sha256:51a379bcaf0e723e84de6c227a934eac4fb8c412fffd552d36115f1540e8b5ca
code: https://github.com/hvdieren/graphgrind @ ba8489575b28c903a6c6d22f91dcad9dd5de819c (MIT); https://github.com/Jaiwen/GraphGrind @ 50997613d820576b5c6f7c27cec14fbbecd773b6 (MIT)
read: full
read_parts: [ICS §I–V, Tables III–IV; ICPP §I–IV, Tables I–II, Figs. 8–9; code app/PageRank.C 28–151, ligra-numa.h 802–866 and 940–1000, graph-numa.h 220–223, 482–489, 640–680] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [shun-2013-ligra]
cited_by: []
```

**Problem and contract.** A NUMA-aware Ligra derivative; PageRank as 10 f64 power iterations.

**How it works.** ICS: 4 destination partitions (one per NUMA node), edge-balanced, three graph copies. ICPP: dense frontiers use a COO cut into 384 destination ranges, Hilbert-sorted inside each, one thread per partition with no atomics (ligra-numa.h 802–866). COO entries are 16 B with the default 64-bit build. The PageRank kernel divides by the degree per edge (PageRank.C:56).

**Results, with their conditions.** 4-socket Xeon E7-4860 v2 (48 cores), Friendster with 125 M ids and 1.81 B directed edges. ICS Table IV, 10 iterations: GraphGrind 38.2 s, Polymer 41.8, Ligra 43.3, Galois 61.2; orkut 1.596 s. ICPP Fig. 9 (read off): about 30 s against about 50 s for Ligra. Fig. 8: LLC misses per kilo-instruction 29.0 at 4 partitions, 15.1 at 384.

**Limits.** A weak kernel and baselines (Ligra, Polymer). For scale: our orkut f64 20 iterations take 0.505 s (official R file) against their 1.596 s for 10 (other machine).

**Takeaways for Everygraph.** Destination partitions do not localize the source reads; the gain comes from Hilbert order, which breaks per-node lists and would need a new codec. Deterministic if partitions are fixed, but in a different order from ours.

**Safe claims and do-not-claim.** Do not claim GraphGrind as a fast PageRank reference: its own kernel and baselines are weak.

**Citation leads.** Graptor (Vandierendonck, ICS'20); iHTL (koohi-2021-ihtl); LaganLighter.

**Decision proposed.** reject.

## sutton-2018-afforest

```yaml
title: Optimizing Parallel Graph Connectivity Computation via Subgraph Sampling
authors: Michael Sutton, Tal Ben-Nun, Amnon Barak
year: 2018
venue: IPDPS 2018
doi: 10.1109/IPDPS.2018.00012
record: crossref:10.1109/ipdps.2018.00012
local: /home/tux/graphlab/papers/kernels/2018-sutton-afforest.pdf sha256:f14984c3833b7c8b9071688ac92645c9bf0aa8f633397e2d36ca3893d7a3d58e
code: https://github.com/michaelsutton/afforest (licence NOASSERTION); GAP cc.cc is the maintained version
read: full
read_parts: [§I–VII, Figs. 1–8, Tables I–III, Lemmas 1–5, Theorems 1–3] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: [dhulipala-2020-connectit]
```

**Problem and contract.** Not covered at this read depth.

**How it works.** `link(u,v)` walks both endpoints to their roots and CASes the higher root to the lower; pointer-jumping compress; two neighbour rounds; the most frequent root is estimated by random probes, then all remaining edges are linked, skipping that component.

**Results, with their conditions.** 2 × 10-core Broadwell, POWER8, P100: 2.49–67.24× over SV; geomean 4.99× across architectures (figure-only, Fig. 8a). After two rounds on "web" (50.6 M, 1.95 B): about 83% linkage. Table II: 1.00–1.19 link iterations per edge.

**Limits.** No per-graph table; first-k sampling depends on vertex order; worst-case link walk O(|V|).

**Takeaways for Everygraph.** Theorem 1 (link is correct for any edge order and any partition into subsets) licenses a one-pass streamed union-find over an O(n) parent array. Invariant π(x) ≤ x makes every root its component's minimum id: canonical labels for any schedule (inference from the lemmas). Test: streamed WCC at budgets 64 MB and 4 GB and 1 and 16 threads must give identical labels on orkut and twitter.

**Safe claims and do-not-claim.** Safe: "link order-independence (Afforest Theorem 1)." Do not quote the 67× for CPUs in general.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** adopt the invariant as the written justification of the WCC label contract.

## szarnyas-2021-lagraph

```yaml
title: LAGraph: Linear Algebra, Network Analysis Libraries, and the Study of Graph Algorithms
authors: Gábor Szárnyas, David A. Bader, Timothy A. Davis, James Kitchen, Timothy G. Mattson, Scott McMillan, Erik Welch
year: 2021
venue: GrAPL @ IPDPSW 2021
doi: 10.1109/IPDPSW52791.2021.00046
arxiv: 2104.01661
record: crossref:10.1109/IPDPSW52791.2021.00046
local: /home/tux/graphlab/papers/kernels/2021-szarnyas-lagraph.pdf sha256:d61efa1f96b928fae8c419debdbaf3725118ed58e8968c4c1276fe79f14e5c87
code: https://github.com/GraphBLAS/LAGraph @ 7543de1f310371c540c23ff5da82705aa4e94ea0 (BSD-2-Clause)
read: full
read_parts: [§I–VII, Algs. 1–7, Tables I–IV; LG_BreadthFirstSearch_SSGrB_template.c:36–248, LAGr_PageRank.c:40–161, LAGr_SingleSourceShortestPath.c:1–60, include/LAGraph.h:645–751] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [yang-2018-graphblas-pushpull]
cited_by: [davis-2023-graphblas1037]
```

**Problem and contract.** A library of algorithms over SuiteSparse:GraphBLAS with a non-opaque Graph object and cached properties (AT, degrees, symmetric structure, self-edge count, emin/emax with VALUE/BOUND/UNKNOWN states, LAGraph.h:690–731); Advanced methods fail if a property is missing.

**How it works.** BFS: masked vxm/mxv over ANY_SECONDI; push/pull with α = 8, β1 = 8, β2 = 512. PageRank: FP32 with a PLUS monoid, sinks handled. SSSP: Δ-stepping with a user Δ and G->emin; "The parent vector is not computed".

**Results, with their conditions.** 20-core E5-2698 v4 (Table III, Feb 2021), GAP vs SuiteSparse: BFS Twitter 0.22 vs 0.33, Road 0.25 vs 3.32; SSSP Twitter 2.02 vs 8.54, Road 0.21 vs 46.79; PR Twitter 15.16 vs 17.21. Roads suffer per-call overhead over about 6,980 iterations.

**Limits.** 2021 numbers (see davis-2023-graphblas1037).

**Takeaways for Everygraph.** Cannot express without extra passes: deterministic parents (needs MIN_SECONDI or a min pass), bit-stable PageRank across thread counts (fixed lanes are outside the model), SSSP parents. Worth taking: the cached-property discipline, including emin/emax states usable to pick Δ (primitives.md § 1).

**Safe claims and do-not-claim.** Safe: "LAGraph BFS returns any valid parent; its PageRank is FP32 with unspecified reduction order." Do not call GraphBLAS slow on 2021 numbers alone.

**Citation leads.** Sridhar et al., Δ-stepping in GraphBLAS (arXiv 1911.06895); FastSV.

**Decision proposed.** adopt the cached-property idea; reject GraphBLAS as a substrate for deterministic outputs.

## then-2014-msbfs

```yaml
title: The More the Merrier: Efficient Multi-Source Graph Traversal
authors: Manuel Then, Moritz Kaufmann, Fernando Chirigati, Tuan-Anh Hoang-Vu, Kien Pham, Alfons Kemper, Thomas Neumann, Huy T. Vo
year: 2014
venue: PVLDB 8(4)
doi: 10.14778/2735496.2735507
record: openalex:W2394534308
local: /home/tux/graphlab/papers/kernels/2014-then-msbfs.pdf sha256:fb7544b54bbfb375e94f36f897566547f468db8fb264b184afd75025a4de1901
code: https://github.com/mtodat/ms-bfs (not cloned)
read: full
read_parts: [§1–7, Listings 1–4, Tables 1–4, Figs. 1–7] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [beamer-2012-dobfs]
cited_by: [wang-2024-clusterbfs]
```

**Problem and contract.** Many BFSs on one graph (all-vertices closeness), sharing explorations on one core without atomics.

**How it works.** ω-bit fields seen/visit/visitNext per node (bit i = BFS i); D = visit[v] & ~seen[n]; aggregated neighbour processing in two phases (60–110% gain); direction optimization; up to 512 BFSs per cache line; grouping sources by degree. Memory P × 3 × N × ω bits.

**Results, with their conditions.** 4 × E7-4870 v2 (60 cores): LDBC 1M all-vertices closeness 2:15 h (one BFS per source) → 0:22 h (DO-BFS) → 0:02 h (MS-BFS) (Table 4); 670 GTEPS (Fig. 5).

**Limits.** Small-world graphs only; 3ω bits per node per run; baselines are single-threaded BFSs; some runs extrapolated.

**Takeaways for Everygraph.** The primitive for exact or sampled closeness and distance distributions (#52, #183 batch pairs). Deterministic by construction; ω is a budget knob; with aggregated processing it streams in node order. Our `multi_bfs` is a 64-bit form of it.

**Safe claims and do-not-claim.** Safe: "12–29× over one DO-BFS per source for closeness on 60 cores." Do not claim it for a single BFS.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** experiment when centralities start, as the multi-source primitive.

## vandergrinten-2019-parallel-adaptive

```yaml
title: Parallel Adaptive Sampling with Almost No Synchronization
authors: Alexander van der Grinten, Eugenio Angriman, Henning Meyerhenke
year: 2019
venue: Euro-Par 2019
doi: 10.1007/978-3-030-29400-7_31
arxiv: 1903.09422
record: crossref:10.1007/978-3-030-29400-7_31
local: /home/tux/graphlab/papers/r2-kernels/2019-vandergrinten-parallel-adaptive.pdf sha256:a60d491d480177b80d859d0597201a06cf0e730cfdd90ec02f33859cb968ca31
code: NetworKit KadabraBetweenness (icebug @ 3299989)
read: full
read_parts: [§1–6, App. A–F, Tables 1–3, Figs. 2–5] (delegated to a helper)
retrieved: 2026-11-30
area: r2-kernels
cites: [borassi-2016-kadabra, brandes-2001-betweenness]
cited_by: []
```

**Problem and contract.** Not covered at this read depth.

**How it works.** Epochs and per-thread state frames for a consistent stop test; epoch-stamped visited marks.

**Results, with their conditions.** 2 × Gold 6154 (36 cores), ε = 0.01: 15.9–18.1× at 32 cores; 65× over the original KADABRA code; orkut-links adaptive phase about 10 s at 16 cores (App. F Table 3).

**Limits.** Its "deterministic" mode depends on the thread count (seed index, check points); Θ(T·n) memory.

**Takeaways for Everygraph.** Adopt the epoch idea with batches keyed by sample index (fixed batch size), never by thread. NetworKit is the timing reference, not an oracle.

**Safe claims and do-not-claim.** Not covered at this read depth.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** adopt, modified.

## vandierendonck-2020-graptor

```yaml
title: "Graptor: Efficient Pull and Push Style Vectorized Graph Processing"
authors: Hans Vandierendonck
year: 2020
venue: ICS 2020, 13 pages
doi: 10.1145/3392717.3392753
record: crossref:10.1145/3392717.3392753
fulltext: owner download (ACM DL), 2026-11-30
local: /home/tux/graphlab/papers/r2-kernels/2020-vandierendonck-graptor.pdf sha256:e164426680b9104bd4a960c9eb2a8631c63473ecee26a0628ce616318c1e1ede
code: https://github.com/hvdieren/graptor (not read)
read: full
read_parts: [§1–7, Figs. 1–12, Tables 1–5]
retrieved: 2026-11-30
area: r2-kernels
cites: [shun-2013-ligra, sun-2017-graphgrind, zhang-2018-graphit, grossman-2018-grazelle, beamer-2012-dobfs]
cited_by: [vandierendonck-2022-sdfp]
```

**Problem and contract.** Vectorize both pull and push edge maps (outer-loop, one vertex
per lane) without atomics and without losing the "skip converged destinations" check.

**How it works.** CleanCut: every vertex has a home partition holding all its in-edges;
one thread runs a partition sequentially (owner computes), so no thread races. Vertices
are degree-sorted, assigned to partitions greedily by in-edge count, relabelled to
contiguous ranges and padded to the vector length. VectorFast: a SELL-like format whose
metadata (remaining degree in K bits, a stop bit) lives in the edge words, so there is
no index array and a converged vertex is skipped in one step. Push: a per-partition
indirection array and edges reordered so no two lanes hit the same destination. A
C++ template DSL (Ligra-style `edgemap`/`vertexmap`) chooses loads or gathers and the
frontier encoding.

**Results, with their conditions.** Xeon Phi 7210 (KNL, 64 cores, HBM as cache), AVX-512,
32-bit ids, 64 threads; orkut, twitter, friendster, RMAT27, USAroad (undirected).
- Skipping converged vertices gives 5–9× for BFS and CC on power-law graphs (Fig. 10).
- Pull beats push 3–10× for BFS, CC, MIS (convergence check per vertex); push beats
  pull for dense-frontier HADI, LVL and APR on skewed graphs (pull/push 0.62–0.98;
  LLC misses per edge for HADI 0.88 pull vs 0.27 push); PR mixed (Table 2).
- 8 → 16 lanes: up to 30.6% (Fig. 11). Formats: pull VectorFast smaller than CSR on
  friendster and USAroad (Table 5).
- Against frameworks (Fig. 12): §5.8 reports average 4.91× over Ligra, 3.22× GraphGrind,
  4.86× GraphIt, 4.06× Grazelle; the abstract reports 2.72×, 2.46×, 2.33× and 4.05×.
  The two sets disagree; neither says how the average was taken.

**Limits.** One KNL machine (slow cores, HBM); BFS, CC, PR only against other
frameworks; sparse iterations not vectorized.

**Takeaways for Everygraph.**
- No change to a takeaway. Owner-computes partitions (all in-edges of a vertex in one
  task) are the race-free push we already get from destination-grouped layouts; with a
  fixed order inside a partition the sums are deterministic (same argument as T1).
- For #52's HyperBall: on skewed graphs Graptor's push was 1.0–1.6× faster than its pull
  for HADI (a HyperANF-like radius estimate). If HyperBall is built, a push arm over
  destination-owned partitions is worth one A/B.
- Vectorization is a small lever on memory-bound kernels (≤ 31% from 8 to 16 lanes);
  skipping converged work is the large one, which our bottom-up BFS and WCC already do.

**Safe claims and do-not-claim.** Safe: "skipping converged destinations gave 5–9× for
pull BFS and CC on power-law graphs (Graptor, Fig. 10, KNL)." Do not quote the 2.33×
over GraphIt without the conflicting 4.86× of §5.8.

**Citation leads.** SlimSell; CVR; VEBO; the follow-up on number formats
(vandierendonck-2022-sdfp).

**Decision proposed.** monitor.

## vandierendonck-2022-sdfp

```yaml
title: Software-Defined Floating-Point Number Formats and Their Application to Graph Processing
authors: Hans Vandierendonck
year: 2022
venue: ICS 2022, 17 pages
doi: 10.1145/3524059.3532360
record: crossref:10.1145/3524059.3532360
fulltext: owner download (ACM DL), 2026-11-30
local: /home/tux/graphlab/papers/r2-kernels/2022-vandierendonck-sdfp.pdf sha256:68ce650e1f7360dcad96faee76d11e50d578133c84e6573d01c1a1497f99e9cb
code: https://github.com/hvdieren/graptor (not read)
read: full
read_parts: [§1–8, Algs. 1–5, Lemmas 1–5, Tables 1–4, Figs. 1–5; appendix code not read]
retrieved: 2026-11-30
area: r2-kernels
cites: [vandierendonck-2020-graptor, gleich-2015-beyondweb, beamer-2015-gap, shun-2013-ligra]
cited_by: []
```

**Problem and contract.** Store vertex properties in narrow custom formats (sign, w
exponent bits, p mantissa bits, zero flag, extra bias) to cut cache and TLB misses;
compute in FP32/FP64. The result must match the full-precision one within the
application's own tolerance, not bit for bit.

**How it works.** For values in [2^m, 2^M] the top exponent bits are a fixed pattern
(Lemmas 1–2), so compaction is a shift and a mask, expansion a shift, a blend and an
add; rounding by truncation (§3–4). 2–6 one-cycle instructions on top of a gather
(Table 1); AVX-512 ternary logic helps. PageRank: contributions c in a 16-bit format
(0 sign, 6 exponent, 10 mantissa bits; Lemma 3: valid while n ≤ 2^(2^5)·(1−d)/2)
until the residual δ < 10⁻³, then FP32; accumulators y in FP64. Accelerated (delta)
PageRank: FP32 first, a signed 16-bit format later (Lemma 4). SSSP: distances in a
16-bit format sized by diameter and weight range (Lemma 5). MIS: 2-bit states.

**Results, with their conditions.** 2 × Xeon Gold 6130 (32 cores), Graptor, vector
length 8 or 16. Baseline: Graptor with FP64 properties (PR, APR) or 4-byte (SSSP, MIS).
- PR (Table 3): +20–40% on most graphs (twitter 47.5%, friendster 30.7%, USAroad 88.5%,
  clueweb 14.8%), narrow format in 22–45% of the iterations; residual ‖x − Px‖₁ < 10⁻⁷
  reached. LLC misses per edge down 1.22–1.61×, instructions per edge up 14–27% (Table 4).
- SSSP +10–35%, but −34% on USAroad, where the longest path is underestimated by
  about 45% (rounding error grows with the diameter). MIS up to +262% (friendster).
- The gain needs vectorized gathers: in scalar code the narrow format sped up only 3 of
  12 graphs (MIS, Fig. 3); speed-up correlates with memory-level parallelism ≥ 1.5.
- 1-bit frontiers: up to +50% for APR on large graphs, up to −7.7% on small ones (Fig. 5).
- GAP's PageRank "fails its own verification step" on twitter, friendster, webcc,
  dimacs, uk-union and clueweb (Table 3, "fail").

**Limits.** No comparison against an FP32 baseline for PR; the narrow phase covers a
minority of iterations at tolerance 10⁻⁷; AVX-512 code; road graphs lose for SSSP.

**Takeaways for Everygraph.**
- **No change for our PageRank.** Our product pull is scalar Rust over f32 or f64 with a
  bit-identical contract. A narrow phase changes the bits, so it would be a new precision
  mode, not a strategy. Its gain was measured over FP64 and needs vectorized gathers. If
  P1 or P3 ever shows our ≫ L3 pull is latency-bound with spare MLP, a 16-bit
  contributions arm could be added; until then, monitor.
- The 2-bit and 1-bit state results support compact per-node state in the frontier and
  peeling layers (`primitives.md` § 2): the cost is a mask, the gain is real on graphs
  whose state exceeds L3.
- When we quote GAP's PageRank as a reference, check that its verifier passed on the
  graph (this paper reports failures on six large graphs).

**Safe claims and do-not-claim.** Safe: "16-bit PageRank contributions in early
iterations gave 20–40% over an FP64 vectorized baseline on 2 × Xeon Gold 6130
(Vandierendonck 2022, Table 3)." Do not claim a gain over FP32 or for scalar code.

**Citation leads.** Grützmacher et al. (16-bit PageRank, Anzt heads); Molahosseini et
al. [56] (half precision PageRank); fixed-point PageRank [61].

**Decision proposed.** monitor.

## vedadi-gargary-2025-hybstepping

```yaml
title: "Hyb-Stepping: Hybrid Stepping for Parallel Shortest Paths"
authors: Ashkan Vedadi Gargary, Sakib Fuad
year: 2025
venue: FCPC 2025 (FastCode Programming Challenge), 48–54
doi: 10.1145/3711708.3723447
record: crossref:10.1145/3711708.3723447
fulltext: owner download (ACM DL, CC BY 4.0), 2026-11-30
local: /home/tux/graphlab/papers/r2-kernels/2025-vedadi-gargary-hybstepping.pdf sha256:56ed47d36ee95a40dc6e98f3483ec148d47336da620c20eb3c537b76c64c5f3f
read: full
read_parts: [§1–6, Tables 1–4, Figs. 1–3]
retrieved: 2026-11-30
area: r2-kernels
cites: [dong-2021-rho-stepping, dong-2024-pasgal, meyer-1998-delta-stepping]
cited_by: []
```

**Problem and contract.** SSSP with positive weights; pick Δ*-stepping or ρ-stepping and
its parameter from graph statistics instead of by hand.

**How it works.** Four ratios of n and the average degree σ = m/n (σ, r = n/σ, n/σ²,
σ/n²) sort a graph into one of eight classes; each class maps to one method and one
parameter (Table 2: Δ = 2^10 or 2^20, ρ = 2^10 or 2^13). Built on Dong et al.'s and
PASGAL's code with small changes (sorted lists, symmetric relaxation, sample of 100 for
ρ's threshold).

**Results, with their conditions.** 24 cores (AWS c5d.12xlarge class); the 8 contest
graphs, which are also the graphs the table was tuned on. 440 M edges/s against 250 M for
the best fixed Δ and 303 M for the best fixed ρ (Fig. 1).

**Limits.** The class boundaries are fitted to the eight evaluation graphs; no held-out
graph; weights are the contest's; no comparison with GAP or Wasp.

**Takeaways for Everygraph.** Confirms T9 (no fixed Δ is good for every graph:
1.5–1.8× here between the best fixed and the best per-graph choice) and adds nothing to
P7's data-only rule Δ = median(sampled w)/average degree, which is derived from the
data and not fitted to a benchmark set.

**Safe claims and do-not-claim.** Safe: "on eight graphs the best per-graph stepping
choice was about 1.5× faster than the best fixed one (Vedadi Gargary and Fuad 2025)".
Do not cite its classifier as general.

**Citation leads.** hu-2025-fcpc-sssp; dantonio-2025-adamw (same contest).

**Decision proposed.** reject (supports T9 only).

## wang-2023-scc

```yaml
title: Parallel Strong Connectivity Based on Faster Reachability
authors: Letong Wang, Xiaojun Dong, Yan Gu, Yihan Sun
year: 2023
venue: SIGMOD 2023 (PACMMOD 1(2))
doi: 10.1145/3589259
arxiv: 2303.04934
record: s2:fb740ebcdbda7094e7eed37f33ee3aa4b6a18ecb
local: /home/tux/graphlab/sota-2026-11-26/papers/kernels/2303.04934.pdf sha256:bb54a8830309fd01e26cfdaf266eea63217887b0f70a3da675c95d0cc1c70d35
code: https://github.com/ucrparlay/Parallel-Strong-Connectivity @ 21550b06154bdc75d82767e749848691485b14db (MIT); PASGAL src/SCC/scc.h:21–180 read
read: full
read_parts: [§1–7, Alg. 1–5, Tables 1–3, Figs. 1, 7–11; App. A proof not read] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [dhulipala-2020-connectit, shun-2014-phasehash]
cited_by: [liu-2025-kcore, jiang-2026-toggletree]
```

**Problem and contract.** Not covered at this read depth.

**How it works.** BGSS: random permutation, prefix-doubling batches (β = 1.5), forward and backward multi-reachability, removal of cross edges; VGC (local BFS up to 512 visits); hash bags; a phase-concurrent hash table for (vertex, source) pairs (O(n log n) whp); trimming.

**Results, with their conditions.** 4 × Xeon Gold 6252, 192 hyper-threads, Table 2: LJ 0.038 s vs GBBS 0.118; TW 0.226 vs 0.387; HL12 95.5 vs 361; k-NN GL5 (diameter 12,059) 0.865 vs GBBS 10.5 vs Tarjan 4.83. Slower than Tarjan only on CH5 (23%). VGC cuts reachability rounds 3–200× (Fig. 10). Ours (S file, 16 threads): twitter-dir 0.744 s vs one-thread Tarjan 16.4 s; roadnet-ca 0.0657 vs 0.0717.

**Limits.** In RAM; random access; labels from a permutation, reproducible with a fixed seed but not canonical.

**Takeaways for Everygraph.** The partition is unique; relabel to the minimum id in one O(n) pass. The pair table grows with log n per node (our C14 cliff: unbounded SCC memory). Streamed SCC would need about D passes per batch: a research item. Our roadnet result (barely above one-thread Tarjan) is where VGC matters most.

**Safe claims and do-not-claim.** Safe: "BGSS prefix-doubling reachability with VGC and hash bags." Do not claim "faster than Tarjan on all graphs" (CH5).

**Citation leads.** A deterministic work–depth tradeoff for SCC (SPAA'25, ACM); semi-external SCC (search).

**Decision proposed.** monitor (in use); run PASGAL SCC on our machine (P5).

## wang-2024-clusterbfs

```yaml
title: Parallel Cluster-BFS and Applications to Shortest Paths
authors: Letong Wang, Guy E. Blelloch, Yan Gu, Yihan Sun
year: 2024
venue: arXiv 2410.17226; HOPC@SPAA 2025 (abstract)
doi: 10.1145/3746238.3746248 (abstract)
arxiv: 2410.17226
record: openalex:W4406142257
fulltext: https://arxiv.org/pdf/2410.17226v2
local: /home/tux/graphlab/papers/r2-kernels/2024-wang-clusterbfs.pdf sha256:07648e1acece2d3caee3ee9d913f91cf9ac0e51feebfe24fb923ef3003feef39
code: https://doi.org/10.5281/zenodo.13905461 (not fetched; licence unknown)
read: full
read_parts: [§1–5, Alg. 1–4, Thm 3.1, Figs. 1, 3, Table 2 (partly garbled), App. A] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [then-2014-msbfs, shun-2013-ligra, beamer-2012-dobfs, blelloch-2020-parlaylib]
cited_by: []
```

**Problem and contract.** BFS from a cluster of k ≤ 64 sources of diameter ≤ d; per node the minimum distance and bit subsets of sources at each offset.

**How it works.** Frontier rounds; each node enters at most d+1 times; edge step `fetch_or` of seen bits plus a CAS to dedup the frontier; direction optimization. Work O(dm(k/w + 1)).

**Results, with their conditions.** 4 × Xeon Gold 6252, 192 hyper-threads, 18 low-diameter graphs, k = 64, d = 2 (Fig. 1, geometric means): 64 sequential BFSs 31.96 s; 64 parallel Ligra BFSs 1.18 s; C-BFS 0.064 s.

**Limits.** Low-diameter graphs; sources must form a tight cluster; relative distances, no parents; directed graphs not evaluated.

**Takeaways for Everygraph.** A deterministic primitive (OR is order-free) for landmark oracles (#96) and sampled closeness. Memory about 30 B per node for k = 64, d = 2.

**Safe claims and do-not-claim.** Safe: "bit- and thread-parallelism compose: about 20–27× each on 96 cores." Do not claim it for arbitrary source sets.

**Citation leads.** Akiba et al. SIGMOD'13 (pruned landmark labelling); Orionet (SPAA'25).

**Decision proposed.** defer until #91/#96 are scheduled; then experiment with MS-BFS.

## wen-2016-semicore

```yaml
title: I/O Efficient Core Graph Decomposition at Web Scale
authors: Dong Wen, Lu Qin, Ying Zhang, Xuemin Lin, Jeffrey Xu Yu
year: 2016
venue: ICDE 2016
doi: 10.1109/ICDE.2016.7498235
arxiv: 1511.00367
record: s2:a5507f52e6ee74bf221eb3231120fb5a45d89444
fulltext: https://arxiv.org/pdf/1511.00367v1
local: /home/tux/graphlab/papers/r2-kernels/2016-wen-semicore.pdf sha256:2dd9a36a0527b4ac09984ebd085005819d6b5fa6bcfa464d5352c8e7dcffcd39
read: full
read_parts: [§I–IV, §VI-A, §VI-C, Alg. 3–5, Theorems 4.1–4.2, Table I, Figs. 3, 9; maintenance §V, §VI-B skimmed] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [montresor-2013-distkcore]
cited_by: []
```

**Problem and contract.** Exact core numbers semi-externally: node arrays in RAM, edges read sequentially from disk.

**How it works.** Locality fixpoint core(v) = max k with ≥ k neighbours of core ≥ k, from degrees; in-place updates in id order; SemiCore* keeps cnt(v) and recomputes v only if cnt(v) < core(v).

**Results, with their conditions.** One thread, Xeon 3.4 GHz, 16 GB, HDD. Orkut (§IV-C): SemiCore* 16.3 s (12 MB reported), in-memory BZ 18.4 s (1070 MB), EMCore 63.2 s. Basic SemiCore passes: Twitter 62, UK 2137, ClueWeb (978 M nodes, 42.6 B edges) 943, under 4.2 GB. Updated nodes per pass on Twitter: 10 M → about 1 M (pass 5) → < 2 K from pass 30 (Fig. 3).

**Limits.** Single-threaded; the pass count depends on vertex order and in-place updates; log-scale bars except orkut; "12 MB" for two arrays of 3.07 M entries looks too low (check).

**Takeaways for Everygraph.** The second k-core strategy with the same answer for the streamed source (m3-03): 8 B per node (core + cnt). Jacobi passes give a pass count independent of threads and budget; fixed-block in-place passes keep it deterministic too. Tests: orkut Jacobi passes ≤ 3× Gauss–Seidel passes with identical core numbers; SemiCore* bytes read ≤ 10 full scans on twitter.

**Safe claims and do-not-claim.** Safe: "semi-external k-core with O(n) memory and sequential scans." Do not claim faster than in-memory in general.

**Citation leads.** "K-core decomposition on super large graphs with limited resources" (arXiv 2021); EMCore; Sarıyüce streaming k-core.

**Decision proposed.** adopt as the reference algorithm for the streamed k-core (m3-03); experiment on pass counts first.

## wen-2025-practicalbfs

```yaml
title: Techniques for Practical Parallel BFS and SSSP
authors: Richard Wen, Quinten De Man, Laxman Dhulipala
year: 2025
venue: FCPC@PPoPP 2025 (CC BY 4.0)
doi: 10.1145/3711708.3723448
record: openalex:W4410037283
fulltext: local copy of the ACM PDF (CC BY)
local: /home/tux/graphlab/sota-2026-11-26/papers/kernels/fcpc25-deman.pdf sha256:e70799c9cd165c6384b256e439256fc924f88565279f4779ae6b1a3dd75b0cee
read: full
read_parts: [§1–3, Tables 1–2, Figs. 1–2] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [beamer-2012-dobfs, dhulipala-2018-gbbs]
cited_by: []
```

**Problem and contract.** Distance-only BFS queries (preprocessing allowed) and SSSP queries after contraction.

**How it works.** Graph-type test: two BFS rounds from a sample; a blow-up of hundreds means dense, under 10 sparse. Direction switch on depth × |frontier| × average degree > n. Bottom-up checks neighbours in descending degree order. Sparse graphs: fixed blocks in a job pool and 8–16 threads instead of 96. Degree-sorted relabelling, 2 MB pages. SSSP: contract degree ≤ 4 vertices by Luby rounds until < 10^6 remain, Δ-stepping (Δ = 2^20) on the core, uncontract.

**Results, with their conditions.** 4 × Xeon Platinum 8160, 192 hyper-threads, mean of 10 sources. BFS (Fig. 1, bars only): 1.15–2× over GBBS on dense graphs, 3–6× on sparse. SSSP (Table 2): NA road Δ-stepping 8.3 s vs 1.9 s with contraction; LJ 0.25 vs 0.16; ER 0.54 vs 0.57.

**Limits.** No code; preprocessing time not reported; descending-degree lists conflict with ascending-id lists; distances only.

**Takeaways for Everygraph.** Our smallest-id parent rule needs ascending-id lists; relabelling nodes by degree keeps both (inference). The two-round blow-up test is a cheap, deterministic graph-type rule for the planner with a seeded sample. Thread cap and block pool for sparse frontiers fit our level loop; test our BFS on roadnet-ca at 4, 8, 16 threads. Contraction is a derived representation for repeated road SSSP (#91).

**Safe claims and do-not-claim.** Safe: "On roads, 8–16 threads beat 96 for BFS on a 4-socket machine." Do not quote the 1.15–2× over GBBS as a table value.

**Citation leads.** Parallel contraction hierarchies (ICS'25, 10.1145/3721145.3725744); HisOrder (FCPC'25).

**Decision proposed.** experiment: the thread cap or pool and the blow-up test; defer contraction until #91.

## whang-2015-datadriven

```yaml
title: Scalable Data-driven PageRank: Algorithms, System Issues, and Lessons Learned
authors: Joyce Jiyoung Whang, Andrew Lenharth, Inderjit S. Dhillon, Keshav Pingali
year: 2015
venue: Euro-Par 2015
doi: 10.1007/978-3-662-48096-0_34
record: crossref:10.1007/978-3-662-48096-0_34
fulltext: author PDF via the Wayback Machine
local: /home/tux/graphlab/papers/r2-kernels/2015-whang-datadriven.pdf sha256:07b172bfd2abed971f5bf4d592f236d7fb0d423e46c6235d5dc1b65891c09f5c
read: partial
read_parts: [method, Tables 4–5] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: []
```

**Problem and contract.** Not covered at this read depth.

**How it works.** Residual push with a worklist (Galois); a vertex is processed when its residual exceeds ε.

**Results, with their conditions.** α = 0.85, ε = 0.01 on the per-vertex residual, 4 × Xeon E7-4860 (40 cores). Table 4, tasks (millions) at 1 thread, power iteration → data-driven push: friendster 3104 → 476; twitter 4297 → 393. Table 5, pld at 40 threads: 132 s → 17 s.

**Limits.** Approximate (residual left behind, ∞-norm bound, loose ε); task counts vary with threads; random writes.

**Takeaways for Everygraph.** Not compatible with the exact contract; a candidate for a labelled approximate mode only.

**Safe claims and do-not-claim.** Do not compare its times with fixed-iteration PageRank.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** reject for the exact contract; monitor for an approximate mode.

## wheatman-2024-byo

```yaml
title: BYO: A Unified Framework for Benchmarking Large-Scale Graph Containers
authors: Brian Wheatman, Xiaojun Dong, Zheqi Shen, Laxman Dhulipala, Jakub Łącki, Prashant Pandey, Helen Xu
year: 2024
venue: PVLDB 17(9)
doi: 10.14778/3665844.3665859
record: openalex:W4401352238
local: /home/tux/graphlab/sota-2026-11-26/papers/kernels/byo-vldb24.pdf sha256:3aa84f738d7734f140a918c15230e88112eba33af543f1c4bf982114066f7015
code: https://github.com/wheatman/BYO (not cloned)
read: full
read_parts: [§1–7, Tables 1–6, Figs. 2–6; Table 5 partly garbled, prose used] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [dhulipala-2018-gbbs, shun-2013-ligra, beamer-2015-gap, azad-2020-gapframeworks]
cited_by: []
```

**Problem and contract.** Compare 27 graph containers on 10 GBBS algorithms × 10 graphs through a thin container API (NeighborSet: map, size, optional early exit and parallel map; GraphContainer: map_neighbors, num_vertices, optional degree, num_edges).

**How it works.** Not covered at this read depth.

**Results, with their conditions.** 2 × Xeon Gold 6338 (64 cores), 16 channels. The minimal API is 1.16× slower than the full one on average (no early exit: LDD 3× on Kron; no parallel map: k-core 1.8× on Twitter). Containers vs CSR: 1.11–1.44×; compressed variants 1.10–1.23× slower than uncompressed. Frameworks (Fig. 6): GAP 1.6× faster than BYO; GBBS ≈ BYO; 1.7× over Ligra; about 4× over GraphBLAS.

**Limits.** Undirected, unweighted; Fig. 6 not like for like (they say so).

**Takeaways for Everygraph.** Our `Source` trait is BYO's container API in all but name; early exit and degree are the must-haves, parallel map inside a list matters for hubs. Same-framework compression was slower here, consistent with ADR 0004 and the planner's raw tier for traversals. Bytes per edge vary 2–10× by graph: the cost model should use measured per-graph bytes.

**Safe claims and do-not-claim.** Safe: "With a fixed framework, container choice changes average time by 1.1–1.4× vs CSR (64 cores)." Do not claim compression never helps (they note it is needed at 100 B+ edges).

**Citation leads.** CPAM, Aspen, Terrace (r9-dynamic).

**Decision proposed.** monitor; evidence for the Source API shape (r11).

## williams-2021-engineering-multiqueues

```yaml
title: Engineering MultiQueues: Fast Relaxed Concurrent Priority Queues (ESA'21); The MultiQueue: A Simple and Fast Relaxed Concurrent Priority Queue (TOPC 2025)
authors: Marvin Williams, Peter Sanders, Roman Dementiev
year: 2021 / 2025
venue: ESA 2021 (LIPIcs 204:81); ACM TOPC 12(4)
doi: 10.4230/LIPIcs.ESA.2021.81; 10.1145/3771738
arxiv: 2107.01350
record: arxiv:2107.01350
local: /home/tux/graphlab/papers/r2-kernels/2021-williams-engineering-multiqueues.pdf sha256:b6c2f2ce40cbc999c39b237d33488f9e6f0fb73a4b2115ea5e345fa4d98710f3; /home/tux/graphlab/papers/r2-kernels/2025-williams-multiqueue-topc.pdf sha256:511f116827439c550ae098f693f836d63b4dda12c3928278e4a53b52b7aa4690
read: partial
read_parts: [ESA §1, §4–6, Table 1, Figs. 5–11; TOPC abstract, §8.5.2, Table 2, Figs. 15–16] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [rihani-2015-multiqueues]
cited_by: []
```

**Problem and contract.** Not covered at this read depth.

**How it works.** Buffers (b = 16), stickiness, NUMA layout, delay metric, termination detection.

**Results, with their conditions.** ESA, EPYC 7702P: fastest relaxed PQs on USA roads, none scales well beyond 16 threads (Fig. 10). TOPC, 128 threads: fastest relaxed-PQ Dijkstra on every graph, up to 50× over sequential Dijkstra (Fig. 15). No Δ-stepping, GAP or ρ baseline.

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** A candidate only if our road SSSP falls behind with natural weights.

**Safe claims and do-not-claim.** Not covered at this read depth.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** defer.

## wu-2024-pagerankapprox

```yaml
title: Efficient and Accurate PageRank Approximation on Large Graphs
authors: Siyue Wu, Dingming Wu, Junyi Quan, Tsz Nam Chan, Kezhong Lu
year: 2024
venue: PACMMOD 2(4), art. 196 (SIGMOD 2025)
doi: 10.1145/3677132
record: crossref:10.1145/3677132
fulltext: https://edisonchan-szu.github.io/publication/PageRank_Approx.pdf
local: /home/tux/graphlab/papers/r2-kernels/2024-wu-pagerankapprox.pdf sha256:ef969de862585701ab915606259f8d75a678b3b72e681678be40c8f050a00945
code: https://github.com/szu-pagerank/PageRank @ 2cbeb94f8c57a73880b79e7acb3063ec5c57d4ac (Apache-2.0)
read: partial
read_parts: [abstract, Table 1, §6 summary] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: []
```

**Problem and contract.** Not covered at this read depth.

**How it works.** CUR low-rank approximation of the transition matrix from sampled rows and columns (CUR-Trans), and a Monte-Carlo T² approximation; Python (NumPy, SciPy, NetworKit).

**Results, with their conditions.** 4 × E7-4830 (56 cores), 2 TB: at 0.1% sampled edges, Friendster 198–215 s against NetworKit 535 s; ground truth NetworKit at τ = 1/(100n); errors shown as box plots.

**Limits.** Approximate and random; not an acceleration of the exact method. The README says earlier code "contained bugs".

**Takeaways for Everygraph.** Not covered at this read depth.

**Safe claims and do-not-claim.** Not covered at this read depth.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** reject.

## yang-2018-graphblas-pushpull

```yaml
title: Implementing Push-Pull Efficiently in GraphBLAS
authors: Carl Yang, Aydın Buluç, John D. Owens
year: 2018
venue: ICPP 2018
doi: 10.1145/3225058.3225122
arxiv: 1804.03327
record: crossref:10.1145/3225058.3225122
local: /home/tux/graphlab/papers/kernels/2018-yang-graphblas-pushpull.pdf sha256:eefb307f4e5df257b1c14b183ab7293b28c6e29b24a521ac049c3fe31c6bfd93
read: full
read_parts: [§1–8, Tables 1–3, Figs. 2–7, Algs. 1–3] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: [szarnyas-2021-lagraph]
```

**Problem and contract.** Not covered at this read depth.

**How it works.** Splits direction-optimizing BFS into direction change, masking, early exit, operand reuse and structure-only.

**Results, with their conditions.** GPU (K40c) vs Ligra on a 4-core CPU. Table 2, kron_g500-logn21 cumulative: 0.874 → 3.932 (masking) → 15.83 (early exit) → 42.44 GTEPS (reuse). road_usa 7155 ms vs Ligra 978 ms.

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** Early exit in pull is worth about 4×, and in index order it yields the smallest parent; check our pull exits early (scan_until does).

**Safe claims and do-not-claim.** Do not cite its CPU claim: the CPU baseline is a 4-core Ligra run.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** monitor.

## yang-2025-oasis

```yaml
title: Oasis: An Out-of-core Approximate Graph System via All-Distances Sketches
authors: Tsun-Yu Yang, Yi Li, Yizou Chen, Bingzhe Li, Ming-Chang Yang
year: 2025
venue: USENIX FAST 2025
record: none (USENIX FAST has no DOI; the TOS 2026 extension, not read, is listed in missing.md)
fulltext: https://www.usenix.org/conference/fast25/presentation/yang
local: /home/tux/graphlab/papers/approx-rust/2025-yang-oasis.pdf sha256:f7d13ded15664a335440609406962aaced0fcfd8cd650dcd8165501f3e8382ae
code: https://github.com/tsunyuyang/Oasis @ 253df1f3401fcacf137120d1e2725f752087b8bf (no licence file)
read: full
read_parts: [§1–6, Algs. 1–3, Tables 1–3, Figs. 6–12 text] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [cohen-2014-ads-hip]
cited_by: []
```

**Problem and contract.** Not covered at this read depth.

**How it works.** Scan-and-merge ADS construction over a P×P grid: destination partition in RAM, source active entries and edge blocks streamed; disjoint destination ranges per block; active entries kept in a separate file (the largest win, 3.3–4.2×).

**Results, with their conditions.** Xeon Platinum 8160, 16 threads, 2 NVMe. soc-LJ in-memory ADS 17.5 GB (k = 16) to 63.4 GB (k = 64); Twitter k = 32 estimation 147 GB in memory vs 1.4 GB Oasis; 13.8× less memory at 1.79× the time. soc-LJ k = 32: P = 4 8.6 GB 676 s; P = 64 668 MB 1236 s.

**Limits.** ADS still 30–60× the graph on disk; largest graph Twitter; no licence.

**Takeaways for Everygraph.** Destination-block partitioning of HyperBall counters over budget transfers directly (max-union is order-free); its active-data separation maps to HyperBall's systolic changed set (inference). Ideas only.

**Safe claims and do-not-claim.** Do not claim it handles Friendster-scale graphs.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** adopt the partitioning idea for HyperBall over budget; reject full ADS.

## zhang-2018-graphit

```yaml
title: "GraphIt: A High-Performance Graph DSL"
authors: Yunming Zhang, Mengjiao Yang, Riyadh Baghdadi, Shoaib Kamil, Julian Shun, Saman Amarasinghe
year: 2018
venue: OOPSLA 2018 (PACMPL 2, article 121)
arxiv: 1805.00923
fulltext: https://arxiv.org/abs/1805.00923
local: /home/tux/graphlab/papers/kernels/2018-zhang-graphit.pdf sha256:dd87f6042ce228ef4a12d15ac53426a3d78e739ca439ec06cbc59f75f298df94
code: https://github.com/GraphIt-DSL/graphit @ 2e0149719b10484ae4caf99257fa9448bc1aa9a9 (MIT; last commit 2021-02-22)
read: partial
read_parts: [§3 (cache and NUMA optimizations), §7 setup, Tables 6–7 and the PR text; code apps/pagerank.gt, test/input_with_schedules/pagerank_benchmark_cache.gt, src/runtime_lib/infra_gapbs/segmentgraph.h, graph.h buildPullSegmentedGraphs (lines 460–520); the earlier full read is delegated (sota-kernels row 11), Cagra card in the earlier review]
retrieved: 2026-11-30
record: arxiv:1805.00923 (PACMPL 2 OOPSLA, DOI 10.1145/3276491)
cites: [shun-2013-ligra, nguyen-2013-galois, zhu-2016-gemini, grossman-2018-grazelle]
cited_by: []
area: r2-kernels
```

**Problem and contract.** A DSL that separates the algorithm from the schedule (push,
pull, frontier form, cache segmenting, NUMA). For PageRank, the cache optimization is
CSR segmenting from Cagra (Zhang et al., BigData'17).

**How it works (code).** `buildPullSegmentedGraphs` cuts the sources into `numSegments`
equal ranges and builds, for each range, a sub-CSR of the in-edges whose source is in the
range: `edgeArray` (4 B per edge), `vertexArray` (8 B per destination present in the
segment) and `graphId` (4 B per such destination, the global id) (segmentgraph.h:11–71,
graph.h:460–520). The pull runs segment after segment; inside a segment, destinations
run in parallel and read only the segment's slice of `contrib`, which fits the LLC. The
schedule is `DensePull` with `configApplyNumSSG(..., "fixed-vertex-count", argv[2])`
(pagerank_benchmark_cache.gt). PageRank values are `double` (apps/pagerank.gt).
- Extra memory: a second copy of the in-adjacency (4 B per entry) plus 12 B per
  (destination, segment) pair. For an undirected graph the number of such pairs equals
  the PNG count at the same width (`counts/png-count.md`).
- Summation order: each destination sums its sources segment by segment in ascending
  order, so the order is ascending source id, the same as GPOP's gather. Deterministic
  (inference from the code: the segments run one after another).

**Results, with their conditions.** 2 × 12-core Xeon E5-2695 v3, 48 hyper-threads,
128 GB DDR3-1600, 30 MB LLC per socket, THP on (§7). Table 6: Friendster (FT) 65.6 M
vertices, 3.6 B edges (each undirected edge counted both ways: the same SNAP graph as
ours). Table 7, PageRank, 20 iterations, f64: GraphIt 32.571 s (1.63 s/iteration),
Gemini 44.60, Grazelle 54.36, Galois 117.468, Ligra 201.0. Twitter (41 M, 1,469 M):
GraphIt 8.707 s. GraphIt is "up to 54% faster than the next fastest" on PR because it
uses cache and NUMA optimizations together (§7.1). The Friendster schedule mixes
segmenting with NUMA placement on two sockets.

**Limits.** Two sockets with NUMA; four DDR channels per socket. A segmented copy of the
graph. The project has been inactive since 2021.

**Takeaways for Everygraph.**
- The only like-for-like external PageRank number on SNAP Friendster in our reading:
  1.63 s/iteration f64 on 2 × 12 Haswell cores. Ours: 34.67 s for 10 iterations f32 =
  3.47 s/iteration, 16 threads, compressed graph in the heap
  (`bench/results/semi-external/20261127T002845Z-2510b9c16c0a.jsonl`, case `pr-ram`).
  Different machines, sockets and precision: this is a scale check, not a ratio. It says
  a 2× gap is plausible; it does not measure one.
- CSR segmenting is the third deterministic layout for #22, beside GPOP/PCPM and PB. Its
  segments are LLC-sized, so its pairs per entry are lower than PCPM's L2-sized parts
  (Friendster: 0.27 at 2^20 nodes against 0.74 at 2^16), but its random reads hit L3,
  not L2. On Zen 4 each CCD has its own 32 MB L3, so a segment must fit 32 MB, and both
  CCDs hold a copy.
- Cheapest falsifiable test: the same lab prototype with a "segment" arm (sources cut
  into L3-sized ranges, a segmented copy of the in-lists) against the PCPM arm, Friendster,
  16 threads, f32.

**Safe claims and do-not-claim.**
- Safe: "GraphIt ran 20 f64 PageRank iterations on SNAP Friendster in 32.6 s on a
  2 × 12-core Haswell (Table 7), the fastest of seven frameworks there."
- Do not claim: "GraphIt is 2× faster than Everygraph": different machine, sockets,
  precision and storage.

**Citation leads.** Cagra (Zhang et al., BigData'17); ordered GraphIt (CGO'20);
GraphIt GPU (CGO'20); Grazelle and Gemini (read by the locality reader); PriorityGraph.

**Decision proposed.** experiment, as one arm of the #22 prototype. Do not adopt the DSL.

## zhang-2020-ordered-graphit

```yaml
title: Optimizing Ordered Graph Algorithms with GraphIt
authors: Yunming Zhang, Ajay Brahmakshatriya, Xinyi Chen, Laxman Dhulipala, Shoaib Kamil, Saman Amarasinghe, Julian Shun
year: 2020
venue: CGO 2020
doi: 10.1145/3368826.3377909
arxiv: 1911.07260
record: crossref:10.1145/3368826.3377909
local: /home/tux/graphlab/papers/kernels/2020-zhang-graphit-ordered.pdf sha256:d68dcc4334ec2d0bfc6aa4059e7ad734fb047a2414cfb160ad1f1b803231b727
code: https://github.com/GraphIt-DSL/graphit @ 2e0149719b10484ae4caf99257fa9448bc1aa9a9 (MIT)
read: full
read_parts: [§1–8, Tables 1–7, Figs. 2–11] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [meyer-1998-delta-stepping, nguyen-2013-galois]
cited_by: [dong-2021-rho-stepping, zhang-2024-mbq, dantonio-2026-mind-the-gap]
```

**Problem and contract.** Not covered at this read depth.

**How it works.** Eager (thread-local) or lazy (Julienne-style) bucketing; bucket fusion: after a global round a thread keeps processing its own local current bucket without a barrier while it holds fewer items than a threshold.

**Results, with their conditions.** 2 × 12-core E5-2695 v3, 48 HT, integer weights [1, 1000) on social graphs. Table 4 SSSP: orkut GraphIt 0.106 s, GAP 0.107, Galois 0.234, Julienne 0.334; RoadUSA 0.224 / 0.765 / 0.276 / 3.685. Table 6, RoadUSA: fusion cuts rounds 48,407 → 1,069 and time 0.77 → 0.22 s; Twitter only 3.55 → 3.09. Table 7: eager beats lazy for SSSP (road 0.22 vs 9.48 s), lazy beats eager for k-core (Twitter 10.29 vs 44.43 s).

**Limits.** Δ autotuned per graph (300–5000 s); no parents; 2 sockets.

**Takeaways for Everygraph.** Fusion only changes which thread relaxes what, so distances stay bit-stable. Check that our SSSP fuses with a threshold of about 1000 (engine.txt: FIFO fusion of 1,024 exists). Lazy bucketing is right for k-core (ours follows Liu).

**Safe claims and do-not-claim.** Safe: "bucket fusion cut RoadUSA rounds 45× and time 3.4× (CGO'20, 24 cores)."

**Citation leads.** Not covered at this read depth.

**Decision proposed.** adopt (verify ours matches).

## zhang-2024-mbq

```yaml
title: Multi Bucket Queues: Efficient Concurrent Priority Scheduling
authors: Guozheng Zhang, Gilead Posluns, Mark C. Jeffrey
year: 2024
venue: SPAA 2024
doi: 10.1145/3626183.3659962
record: crossref:10.1145/3626183.3659962
fulltext: https://www.eecg.utoronto.ca/~mcj/papers/2024.mbq.spaa.pdf
local: /home/tux/graphlab/papers/r2-kernels/2024-zhang-mbq.pdf sha256:b96d9dc34b9186256139b729d6cd4bb2fa105a82c4f8be816383e3e59c50a86e
read: full
read_parts: [§1–4.3, Tables 1–5, Figs. 1–6] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [rihani-2015-multiqueues, postnikova-2022-smq, zhang-2020-ordered-graphit, nguyen-2013-galois]
cited_by: []
```

**Problem and contract.** Not covered at this read depth.

**How it works.** A MultiQueue of multi-level bucket queues (64 buckets + overflow), Δ coarsening, batching, prefetching.

**Results, with their conditions.** 2 × 24-core Xeon 8260, 48 threads, weights [1, 255], Table 5: LJ MBQ 0.106 s, OBIM 0.101; Twitter 1.24 / 1.69; USA 0.482 vs OBIM 0.335. Table 2: Julienne Δ-stepping on USA has all buckets below 4096 tasks (about 352 per bucket).

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** Explains the barrier cost of road SSSP (tiny buckets) and why fusion or asynchrony matters.

**Safe claims and do-not-claim.** Not covered at this read depth.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** monitor.

## zhi-2024-corograph

```yaml
title: CoroGraph: Bridging Cache Efficiency and Work Efficiency for Graph Algorithm Execution
authors: Xiangyu Zhi, Xiao Yan, Bo Tang, Ziyao Yin, Yanchao Zhu, Minqi Zhou
year: 2023
venue: PVLDB 17(4), 891–903
doi: 10.14778/3636218.3636240
record: crossref:10.14778/3636218.3636240
fulltext: https://www.vldb.org/pvldb/vol17/p891-zhi.pdf
local: /home/tux/graphlab/papers/r2-kernels/2024-zhi-corograph.pdf sha256:ab4d3e31b595effbbe57d5de6927d7d6b28e240fcdbe07359fc9988322813453
code: https://github.com/DBGroup-SUSTech/corograph @ 220e0d30b6de9c367478da20ed4e8fdc07d26258 (Apache-2.0; Galois-based)
read: full
read_parts: [§1–7, Tables 1–5, Figs. 10–11; code app/pr/crg-pr.cpp 1–208, libcoro Executor_EdgeMap.h 1–110, Partition_Graph.h 180–205] (delegated; Table 5 re-checked by the area author)
retrieved: 2026-11-30
area: r2-kernels
cites: [lakhotia-2020-gpop, zhang-2018-graphit, nguyen-2013-galois, zhu-2016-gemini]
cited_by: []
```

**Problem and contract.** Combine priority-ordered (work-efficient) frontiers with cache-efficient scatter/gather, plus coroutine software prefetching.

**How it works.** Messages scattered into L2-sized blocks (2^18 vertices) through per-thread buffers; one thread gathers a block; C++20 coroutines (2 per thread, groups of 64–128 vertices) issue prefetches that switch off after a block has served about n_b vertices; 64 B offset entries per node with inline edges.

**Results, with their conditions.** Server B: Xeon Gold 6230R, 2 sockets (NUMA scheduling is described in §6), 640 GB. Table 2: Friendster 125 M vertices, 3,612 M edges (the SNAP edges with sparse ids). Table 5, Friendster, PageRank seconds at 16 / 32 threads: Galois 6.99 / 3.86 (racy, see below), GPOP 8.61 / 7.66, CoroGraph 7.52 / 6.43. Table 4, orkut, 8 threads, server A (Gold 5122, 4 cores): GPOP 738 ms, CoroGraph 680, GraphIt 1173, Gemini 1208. §7.2: CoroGraph only matches GPOP on PageRank. The iteration count is not stated in the table; the reader infers 10 vanilla iterations from Table 4's edge counts (inference). SSSP baselines use Bellman–Ford for Ligra, Gemini and GPOP (confirms the earlier note).

**Limits.** The public PageRank code is broken as read (not run): `scatterFunc` returns `curpr[src]/deg[src]` as uint32 (crg-pr.cpp:43), which is 0, so the frontier empties after one pass. The paper's numbers came from other code. Sockets and memory channels are not given. The text and Table 4 disagree on which systems ran PageRank-delta.

**Takeaways for Everygraph.** Two things. (1) **The only third-party GPOP number on SNAP Friendster's 3.61 B adjacencies: 8.61 s at 16 threads on a 2-socket Gold 6230R (Table 5).** Ours: 34.67 s for 10 f32 iterations at 16 threads (X file). A 2-socket Cascade Lake has about 12 DDR4-2933 channels against our 2 DDR5 channels (inference from the processor model; the paper does not say), so the 4× is mostly a different memory system: a scale check, not a ratio. (2) Coroutine prefetch targets latency; if our pull is bandwidth-bound it helps little. Plain software prefetch of rank[u] a fixed distance ahead in the decoded in-list is the cheap, deterministic form.

**Safe claims and do-not-claim.** Safe: "CoroGraph reports GPOP at 8.61 s and itself at 7.52 s for PageRank on Friendster (3.61 B edges) at 16 threads on a 2-socket Xeon Gold 6230R (Table 5)." Do not claim the iteration count or a ratio against our time.

**Citation leads.** Galois PageRank-delta; Syze (TPDS'23, built on GPOP, claims up to 2.81× over GPOP; not obtained).

**Decision proposed.** reject CoroGraph; experiment with plain prefetch (T1 of the locality reader, P4 in synthesis).

## zhou-2024-gograph

```yaml
title: Fast Iterative Graph Computing with Updated Neighbor States (TKDE title: GoGraph: Accelerating Graph Processing Through Incremental Reordering)
authors: Yijie Zhou et al. (Northeastern University, China)
year: 2024
venue: arXiv 2024; IEEE TKDE 38(1), 366–379 (January 2026)
doi: 10.1109/TKDE.2025.3623928 (read, owner download)
arxiv: 2407.14544
record: arxiv:2407.14544
fulltext: https://arxiv.org/pdf/2407.14544
local: /home/tux/graphlab/papers/r2-kernels/2024-zhou-gograph.pdf sha256:a50c08227eb02986cbcc6c94892a70def659f3cb2a57c5ffdec6e2f60a605212 (arXiv); /home/tux/graphlab/papers/r2-kernels/2026-zhou-gograph-tkde.pdf sha256:60a08ccca769b7854344a1cefad961cca554c2e650f98d73a108af0c262c3f55 (TKDE)
code: https://github.com/iDC-NEU/GoGraph @ d1a6f7320f21aff29cbaaf496472f662496a89bb (no licence file: ideas only)
read: full
read_parts: [arXiv §I–II, §IV outline, §V, Tables I–II; code test/pagerank-async.cpp (delegated); TKDE §I–VIII, Theorems 1–3, Figs. 1–11 in full, 2026-11-30 (area author); the TKDE supplementary material not read]
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: []
```

**Problem and contract.** Find a vertex order that cuts the rounds of iterative algorithms run in place ("asynchronously"). Same fixed point within the threshold.

**How it works.** A metric M(order) counts "positive" edges (source before destination), a feedback-arc-set objective (NP-hard). Heuristic: remove hubs and isolated vertices, partition the rest (Louvain or METIS), insert vertices greedily where they add most positive edges, then put the removed vertices back. "Async" in the test code is a single-threaded in-place push-delta PageRank with threshold 1e-8.

**Results, with their conditions.** Xeon Gold 6248R, 98 GB; stop at per-vertex change < 1e-6. Table II, cit-Patents (3.77 M nodes, 18.2 M edges), PageRank async rounds: default order 99, DegSort 77, Gorder 76, Rabbit 75, GoGraph 54 (−45%); M/|E| 0.07 → 0.76. Over six graphs (11 k to 4 M nodes): rounds −52% on average, speed-up 2.10×. Jacobi round counts appear only as bars. The reorder time was not found.

**Limits.** Small graphs (largest LiveJournal). The gain needs in-place updates. The partitioner may be randomized. A multi-pass preprocessing step.

**Takeaways for Everygraph.** Only as the vertex order of a deterministic block Gauss–Seidel (see gleich-2010-innerouter): inside fixed blocks, only forward edges within the block help, so the useful metric is M restricted to intra-block edges. The order is a relabel at ingest (m1-14), so no extra pass per iteration. Cheapest test: compute intra-block M/|E| for our ingest order and a BFS order at blocks of 4 K and 64 K nodes; below about 0.2 block Gauss–Seidel will gain little. Licence: none; idea only.

**Safe claims and do-not-claim.** Safe: "Reordering for in-place iteration cut PageRank rounds by 45% on cit-Patents at threshold 1e-6 (GoGraph Table II)." Do not claim: any gain for synchronous (Jacobi) PageRank, or on billion-edge graphs.

**Citation leads.** Gorder, Rabbit order, HubSort (orderings); feedback arc set heuristics; the TKDE version (closed).

**Decision proposed.** experiment, only as the order for block Gauss–Seidel; do not adopt GoGraph itself.

**TKDE version (read in full, 2026-11-30).** The journal text keeps the static method
and adds § V, incremental reordering for evolving graphs: a normalized metric
M' = M/|E|; only an inserted negative edge or a deleted positive edge triggers a move;
Theorem 3 says at most one more edge can turn positive, at the source or the
destination; three heuristics move the vertex with fewer neighbours, the one with more
negative edges, or both. Conditions that matter for us:
- "All graph algorithms" run on a **single-threaded** engine written for the paper
  (§ VI-A). No parallel result exists.
- Static speed-ups (Fig. 7: 2.13× on average, up to 4.46×) are over a **random
  permutation** of the ids; over Rabbit order 1.33×, over Gorder 1.67×. The rounds
  table of the arXiv version (Table II) is not in the journal text (moved to the
  supplement, not read).
- Dynamic runs (Figs. 9–11): incremental reordering cuts end-to-end time (reorder plus
  PageRank) by 40–48% against full reordering by other methods, on US road, a Delaunay
  mesh and two temporal graphs.
No takeaway changes: the static idea still matters only as the order of a deterministic
block Gauss–Seidel (T10), and the parallel case is untested. The incremental part is
r9-dynamic material (an order kept near-good under edge updates).

## zhu-2016-gemini

```yaml
title: Gemini: A Computation-Centric Distributed Graph Processing System
authors: Xiaowei Zhu, Wenguang Chen, Weimin Zheng, Xiaosong Ma
year: 2016
venue: OSDI 2016
record: none (USENIX, no DOI)
fulltext: https://www.usenix.org/system/files/conference/osdi16/osdi16-zhu.pdf
local: /home/tux/graphlab/papers/r2-kernels/2016-zhu-gemini.pdf sha256:8ddf0f464795c41440d144dcc219d417212cb39cd31f8220bf0f1abbee0ac167
code: https://github.com/thu-pacman/GeminiGraph @ 170e7d36794fdcaca077f23bd0cd76e8ccab9e74 (Apache-2.0)
read: partial
read_parts: [§2, §4, §5.1, §7.1, Tables 1–3; code toolkits/pagerank.cpp, core/graph.hpp 97–214, 406–480, 1413–1450, 1693–1800] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: []
```

**Problem and contract.** Distributed push/pull with chunk partitioning; f64 PageRank; single-node numbers matter here.

**How it works.** Contiguous vertex chunks, split again per socket and into 64-vertex mini-chunks with work stealing. Dense mode: each socket holds a CSC of edges whose source lies in its sub-chunk; partial sums per (destination, socket) are applied with an atomic add (graph.hpp 1693–1800). The locality term of chunking is off on one machine (α = 0 at p = 1, graph.hpp:214).

**Results, with their conditions.** Table 3, twitter-2010 (41.65 M, 1.468 B), 20 iterations, one node with 2 × E5-2670 v3 (24 cores): Gemini 12.7 s, Ligra 21.2, Galois 19.3. GraphIt Table 7: Gemini 44.60 s on SNAP Friendster, 20 iterations.

**Limits.** Partial sums arrive in no fixed order: not deterministic. On one socket the scheme reduces to pull plus an extra pass.

**Takeaways for Everygraph.** The only analogue on our machine is treating the two CCDs as sockets; half of Friendster's f32 vector is still 4× the 32 MB L3, so little gain is expected (inference).

**Safe claims and do-not-claim.** Not covered at this read depth.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** reject; monitor only if bins are ever sized per CCD.
