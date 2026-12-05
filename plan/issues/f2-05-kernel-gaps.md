---
title: Kernel gaps to the best known implementations: lab arms for components, k-core, SSSP, PageRank and strong components
milestone: F2 · Engine on every machine
labels: type:experiment, area:algorithms, P1, risk:medium, size:L, lab-evidence
---
**Goal.** For each kernel whose official comparison shows a gap, find the cause and either close it with a design that keeps the same bits, or record why it stays.

**Context.** Official, orkut, 16 threads (`bench/results/references/20261127T023349Z-2510b9c16c0a.jsonl`): PageRank 1.11× GAP, components 1.43× GAP Afforest, SSSP (f64) 1.25× GAP, k-core 1.26× Parallel-KCore. The arms come from `docs/research/review-2026-12/r2-kernels/synthesis.md` § 3 and § 5. Their frontier numbers (Toggle Tree, FastCC) are leads, not targets (REPORT § 11 item 9).

**Arms.** Each is a lab copy of the product kernel, an interleaved A/B against the product kernel and the best known code on the same graphs and threads, with result hashes compared. An arm whose gain does not hold across the graphs is dropped and the result recorded.
- [ ] **Components, after FastCC** (r2 T18, P9): max-degree root from stored degrees, one edge-split push, per-worker pull with early exit, union–find on the rest, canonical labels. orkut, twitter-sym, Friendster; against `components.rs` and GAP Afforest.
- [ ] **Components on community orders**: WCC was 1.2–2.0× slower on community orders than on input ids (`lab/m1-09-hierarchy-order/results/README.md`); find the cause, and compare first-neighbour against hybrid k-out sampling on a web graph in crawl order (uk-2005, once in the registry).
- [ ] **k-core sets and hub counters** (r2 T6, P6): hierarchical-bitmap active set and frontier; separately, exact per-worker hub counters instead of sampled degrees. The exact counts of sampled hubs read 3.53 G entries on twitter-sym, 1.47× the graph (`lab/m3-27-frontier-counters/README.md`). orkut, twitter-sym; against Parallel-KCore.
- [ ] **SSSP** (r2 T9, P7): Δ = median of sampled weights ÷ average degree; natural weights (an OSM extract) against uniform; integer against f64 costs, to separate the representation from the algorithm; count rounds and relaxations. Against GAP and PASGAL. The one-thread slowdown of SSSP on `Buckets` (PR #548) is fixed by {{#f2-22-sssp-relax-locality}}; the 16-thread gap is {{#f2-25-buckets-at-16-threads}} (`docs/FINDINGS.md` § F2-22).
- [ ] **PageRank on raw arrays**: after PR #339 `pr32` was 1.10× the lab at 16 threads (`bench/results/edge-map/20261127T062155Z-3b3befb5cf63.jsonl`). Candidates: the loop-count pass for strengths, the f64 strengths read per iteration, the inner loop. Also weighted PageRank on a per-pair column against unweighted.
- [ ] **Strong components** (PR #277): BGSS without vertical granularity control and hash bags; against GBBS and PASGAL SCC on web-google, roadNet-CA, twitter-2010.
- [ ] **Triangle intersection skew** (review of PR #638): `SKEW = 32` in `triangles.rs` is provisional; ratios 8, 16, 32, 64 and merge only, on orkut, twitter-sym, a web graph and a road graph, by instruction and cycle counts (`perf stat`), with the same counts; against GAP's merge and GBBS's intersection. Also from that review (NITs 8 and 10): transitivity rounds three times once the wedge sum passes 2^53 (u128 → f64 twice, then the division), so it can be 1 ulp from the correctly rounded quotient; compute it from the two u128 values or state the limit in the fact's doc. The counting sort in `ranks` and the prefix sum in `orient` are serial O(n) loops; make them parallel when the kernel is next changed.
- [ ] **In-adjacency transpose** (PR #239): count pass and scatter against the lab's raw transpose on twitter-2010 (the product's official run before F2: `bench/results/transpose/20261127T010049Z-2510b9c16c0a.jsonl`, 16 and 32 threads, 4 and 24 GiB); the stable-scatter design of {{#f2-06-ingest-product}} is one arm.

**Design.** Production and research codes first: GAP, GBBS, ConnectIt, Parallel-KCore, PASGAL are the references built under `bench/` ({{#m3-12-perf-tracking}}). Each arm that wins lands in the product kernel on the shared primitives, with its registry entry's counted work updated.

**Acceptance criteria**
- [ ] SSSP on road graphs: on europe-osm ours ran more than 2.5 min per source before it was stopped, against PASGAL's 0.87 s (PR #529, exploratory); find the cause (Δ choice, bucket structure, frontier handling) and record an interleaved A/B against PASGAL and GAP on two road graphs.
- [ ] Long chains: k-core and BFS on `path-29` (537 M nodes, PR #551) take O(n) rounds, and k-core had not finished after 10 min. A round's fixed cost (frontier setup, thread wake-ups) is found and cut so a round that touches a few nodes costs a few nodes' work, as GBBS's sparse rounds do; the path and roadnet-ca recorded before and after. BFS done by PR #649 (the node-set marks as a tree; paths of 2^24 and 2^26 nodes before and after in `lab/f2-04-bfs-parents`). Left: k-core on `path-29`, and BFS on `path-29` itself (it needs more than the 8 GB limit).
- [ ] Each arm above has a lab README with the interleaved A/B (ratio with interval, graphs, threads, precision, storage) and a decision: landed, or dropped with the cause.
- [ ] Each landed arm keeps result hashes identical on the determinism grid ({{#m3-11-determinism-ci}}).
- [ ] The official window of {{#f2-99-close}} records the final comparison per kernel; each remaining gap has its cause and an issue.

**Depends on** {{#f1-03-node-array}}, {{#m3-12-perf-tracking}}
