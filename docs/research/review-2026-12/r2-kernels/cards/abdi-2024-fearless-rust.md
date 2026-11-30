---
id: abdi-2024-fearless-rust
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
---
**Problem and contract.** Can PBBS-style parallel code be written in safe Rust at no cost? 14 benchmarks; a taxonomy of write patterns (read-only, stride, block, divide and conquer; single/range indirect with run-time checks; arbitrary writes needing atomics or locks).

**How it works.** Not covered at this read depth.

**Results, with their conditions.** c5.metal, 24 cores, one socket, rustc 1.69, Rayon 1.7 vs OpenCilk 2.0: geomean 1.09× faster at 1 thread, 1.44× slower at 24; every benchmark scales worse; uniqueness checks up to 2.8×; mutexes for large structs 4×; relaxed atomics almost free; 29% of shared accesses irregular.

**Limits.** One machine; Rayon runtime and code generation not separated.

**Takeaways for Everygraph.** Policy for our kernels: relaxed atomics (fetch_min on f64 bits for non-negative values), no SeqCst, unchecked indexing only in a small audited module (our branded indices), no Rayon join for tiny frontiers. Test: our SSSP relax loop with fetch_min(Relaxed) vs a SeqCst CAS loop on orkut at 16 threads. Relevant to the measured 1.09–1.10× of our generic PageRank over the lab kernel (engine.txt Q3).

**Safe claims and do-not-claim.** Safe: "a faithful Rust port of PBBS was 1.44× slower at 24 threads (SPAA'24)." Do not claim safe Rust is zero-cost for graph kernels.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** adopt as guidance (an ADR on memory ordering and unsafe modules).
