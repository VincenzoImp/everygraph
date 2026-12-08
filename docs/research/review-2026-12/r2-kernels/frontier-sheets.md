# r2-kernels: frontier sheets, one per kernel

For each kernel we have: the best known algorithm, the best known implementation, its
technique, its memory, out-of-core support, determinism, our distance from it and why,
and the cheapest experiment.

**Our numbers.** Official, this machine (Ryzen 9 7950X, 16 cores, 61 GB, dual-channel
DDR5, 2 × 32 MB L3), 16 threads unless stated:
- R = `bench/results/references/20261127T023349Z-2510b9c16c0a.jsonl`: orkut (3.07 M
  nodes, 234.4 M adjacencies), every tool validated against ours, raw arrays in the
  heap, median of 6 processes × median of 5 runs, generic flags, pinned to 16 cores.
  Medians recomputed from the file for this review.
- E = `bench/results/edge-map/20261127T062155Z-3b3befb5cf63.jsonl` (orkut, best of 5).
- C = `9f0476a5d069:bench/results/components-kcore/20261127T010952Z-2510b9c16c0a.jsonl` and
  `…20261127T064455Z-3b3befb5cf63.jsonl` (lj, orkut, twitter-sym, Friendster; best of 5).
- S = `9f0476a5d069:bench/results/scc/20261127T005526Z-2510b9c16c0a.jsonl` (twitter-dir, roadnet-ca).
- X = `bench/results/semi-external/20261127T002845Z-2510b9c16c0a.jsonl` (Friendster).

R uses the median of 5 runs per process and E/C use the best of 5: their numbers are not
interchangeable. k-core on orkut is 0.572 s in R and 0.397 s in C at the same revision;
the statistic and the pinning differ (min/max 0.500/0.596 in R, 0.389/0.508 in C).

Paper numbers come from 2- or 4-socket servers. They are scale checks, never ratios.

---

## PageRank

| Field | Content |
|---|---|
| Best algorithm | Power iteration (Jacobi) for a fixed number of iterations. For state ≫ L3: the same arithmetic with cache blocking: partition-centric scatter/gather (PCPM, GPOP), propagation blocking, CSR segmenting. Convergence acceleration: see card list of the convergence reader (`cards.md`: kamvar-*, gleich-*, sahu-*). |
| Best implementation, in L3 | GAP `pr_spmv` (Jacobi pull, one accumulator per node, sum in list order). R, orkut, f64, 20 it.: GAP 0.456 s, GBBS 0.502, ours 0.505 (1.11× GAP), NetworKit 2.74. After PR #339 (E, best of 5): ours compressed f64 0.419, raw 0.462; the lab's hand-written kernel 0.425. No R row exists after #339. |
| Best implementation, state ≫ L3 | No same-machine number. Scale checks: GPOP 8.61 s at 16 threads on Friendster's 3.61 B edges, 2-socket Gold 6230R, about 10 iterations f32 (zhi-2024-corograph Table 5); iHTL 0.627 s/it f64 on a 1.8 B-edge Friendster, 2 × Gold 6130 (koohi-2021-ihtl); GraphIt on SNAP Friendster 1.63 s/it f64 (2 × 12 Haswell, 48 HT; zhang-2018-graphit); GPOP 0.805 s/it f32 on a 2.57 B-edge "friend" (2 × 18 Broadwell or 2 × 8 Ivy Bridge; lakhotia-2020-gpop); DPB 2.12 s/it vs GAP pull 3.72 on Friendster with 124.8 M ids (2 × 8 Ivy Bridge; beamer-2017-propagation). Ours: 3.47 s/it f32, compressed in the heap (X, `pr-ram`, 34.67 s / 10). |
| Technique | Restrict random reads of the contribution vector to a cache-sized part: one value per (source, destination part) written sequentially, then gathered per part. |
| Memory | Pull: CSR + 3 vectors. PB: + 4–8 B per edge. PCPM: + 4 B per edge + 8 B per pair. GPOP as coded: + 12 B per edge + 4 B per pair, ≈ 70 GB on SNAP Friendster at 16 threads (arithmetic; more than this machine has). |
| Out of core | Ours: semi-external, 1.35–1.47× of RAM on Friendster (X). PCPM/GPOP/GraphIt: none, though their layouts are sequential and fit a 2-D grid (m9-07). |
| Determinism | Ours: bits for any thread count and source. GAP: per-node sums in list order (its scores are deterministic; its error reduction is not). GPOP DENSE and CSR segmenting: ascending source order per destination (from the code). PB with bins per fixed source chunk: the same. |
| Distance and why | In L3: 1.1× of GAP (R, before #339). Beyond L3: unknown here; a 2× gap is plausible from GraphIt's number (scale check, not a ratio). Cause: our pull reads about one cache line per entry when the 262 MB f32 vector is far larger than L3 (Beamer measured 0.91 lines/edge for the same pull form on Friendster). |
| Cheapest experiment | **P1** in `synthesis.md`: a lab partition-centric PageRank with lane bits, Friendster, 16 threads, interleaved with the product pull. |

## BFS (with parents)

| Field | Content |
|---|---|
| Best algorithm | Direction-optimizing BFS (Beamer). High diameter: VGC local search (PASGAL). |
| Best implementation | GAP and GBBS on low-diameter graphs. R, orkut, mean of 64 sources: GAP 0.0156 s, GBBS 0.0192, PASGAL 0.0247 (distances only: PASGAL has no parents, bfs.h:217, a different contract), **ours 0.0836 (5.4× GAP)**. High diameter: PASGAL 4–7× over GAP on OSM roads (their machine). |
| Technique | Push/pull switch; GAP keeps −degree in the parent array; bottom-up stops at the first parent found. |
| Memory | PASGAL: nine hash bags of ≥ 2n entries each, about 85–160 B per node (inference from its code, dong-2024-pasgal). GAP: parents 4 B + 2 bitmaps/queue. Ours: 4–8 B + 2 NodeSets; anon peak orkut 0.98 GiB vs GAP 1.85 (lab README, exploratory). |
| Out of core | Ours: semi-external (frontier bitsets in RAM); none of the references. |
| Determinism | GAP/GBBS: any valid parent (race). Ours: the smallest parent one hop closer. |
| Distance and why | 5.4× slower. **Not the price of determinism.** GAP's bottom-up step (gapbs `BUStep`, bfs.cc:46–64, read by the area author) scans each unvisited node's in-list in order and takes the first frontier neighbour: with sorted lists that is our rule, the smallest parent one hop closer. Only GAP's top-down step races (CAS, bfs.cc:67–89). Our extra cost is a third pass over every reached list (BFS with parents is 4.3× BFS without, exploratory A/B, `lab/m3-12-reference-runs/results/ab-bfs-parents-orkut.txt`). GAP's other speed sources: −degree in the parent array (no offset reads for the switch test), bitmap frontiers bottom-up, thread-local queue buffers (beamer-2015-gap). |
| Fix | Find the parent during the traversal: bottom-up as GAP does; top-down by `fetch_min` on the parent (priority update, about 10% over CAS in Shun et al. SPAA'13) with a separate visited bit. Same answer as today, no extra pass. Add GAP's −degree encoding and thread-local buffers. Out of core, S6 of sota-review-2026-11 is the same idea. |
| Cheapest experiment | **P2**: the two-line change in a lab copy of `traversal.rs`, orkut and roadnet-ca, interleaved A/B, parents compared bit for bit with the product. |

## SSSP

| Field | Content |
|---|---|
| Best algorithm | Δ*-stepping / ρ-stepping (PASGAL); Wasp (asynchronous work stealing, SC'25): 2.2× geomean over tuned baselines at 128 threads, but only 1.3–1.4× over GAP on orkut and about parity near 16 threads (dantonio-2025-wasp); Δ chosen from the weights. |
| Best implementation | R, orkut, pair costs 1–255, mean of 64 sources: GAP f64 0.185 s, GAP int32 0.128, PASGAL int 0.227, **ours f64 0.232 (1.25× GAP f64)**. Wasp not run here. |
| Technique | Buckets with fusion (GAP), lazy frontier and local queues (PASGAL). |
| Memory | Ours anon 2.74 GiB, GAP f64 4.55, PASGAL 2.78 (orkut, exploratory). |
| Out of core | none anywhere. |
| Determinism | Distances unique for all (also in floats if every addition uses one precision; inference in dantonio-2025-wasp); ours bit-identical. Wasp and GAP give no deterministic parents. |
| Distance and why | 1.25× GAP at the same precision; the int32 GAP row shows precision costs GAP itself 1.45×. sota-2026-11 G2: extra passes over shared bitsets per step. |
| Cheapest experiment | Wasp (int32/float32 builds) as a same-machine reference (P5); Wasp's leaf pruning, list splitting and pull-before-push for degree ≤ 8 behind a flag in `sssp.rs`; GBBS edgeMapBlocked if Σdeg ≫ live outputs (dhulipala-2018-gbbs). |

## WCC

| Field | Content |
|---|---|
| Best algorithm | ConnectIt: k-out sampling + union-find (UF-Rem-CAS), skip the largest component. |
| Best implementation | R, orkut: GAP Afforest 0.0127 s, **ours 0.0181 (1.43× GAP)**, ConnectIt 0.0190, GBBS default 0.0344, NetworKit 0.251. Friendster: ours 0.476 s compressed (C, best of 5); no same-machine reference row is official. |
| Technique | Sample two neighbours per node, find the giant, finish only the rest. |
| Memory | Ours 0.96 GiB anon on orkut vs GAP 1.84, ConnectIt 1.06 (exploratory). Friendster ours 15.16 GiB anon, ConnectIt 15.97 (exploratory, lab README). |
| Out of core | Ours streamed: 1.010 s vs 0.479 s in RAM on Friendster (X: two passes, `sample: true` is always passed; engine.txt Q1). |
| Determinism | Labels = smallest node in ours. Afforest's Theorem 1 (link correct for any edge order and any partition into subsets) and its invariant π(x) ≤ x make the minimum-id label canonical for any schedule, chunking or streaming order (sutton-2018-afforest; inference from its lemmas). |
| Distance and why | 1.43× GAP on orkut, level with ConnectIt. Unknown on large graphs. FastCC (TACO'26, read in full) beats GAP's Afforest by 1.28–3.06× on real power-law graphs at 64 cores with HBM and 1.3–3.5× at 96 cores on DDR5 (Tables 3, 5); its 10.6–55.5× headline is a mean over 12 baselines, most non-sampling (jia-2026-fastcc, T18). |
| Cheapest experiment | Official twitter-sym and Friendster rows of GAP and ConnectIt (P5); a FastCC-style lab arm (P9); streamed WCC with `sample: false` (one pass). |

## SCC

| Field | Content |
|---|---|
| Best algorithm | BGSS (prefix-doubling multi-reachability, VGC, hash bags), in PASGAL. |
| Best implementation | PASGAL: LJ 0.033 s, TW 0.192 s (4 × 24 cores, 192 HT; PASGAL Table 4). No same-machine reference. Ours (S): twitter-dir 0.744 s at 16 threads against sequential Tarjan 16.4 s; roadnet-ca 0.0657 s against Tarjan 0.0717 s. |
| Memory | Ours: the pair set is unbounded (engine.txt C14). |
| Out of core | none anywhere. |
| Determinism | Labels unique in ours (minimum id). |
| Distance and why | Unknown. On roads we barely beat one-thread Tarjan; PASGAL reports 4–19× over GBBS on large-diameter graphs. |
| Cheapest experiment | PASGAL SCC and GBBS SCC on twitter-dir and roadnet-ca, same machine (P5). Newer work: Fast-SCC claims only 1.03× over BGSS. |

## k-core

| Field | Content |
|---|---|
| Best algorithm | Liu, Dong, Gu, Sun (SIGMOD'25): online peeling with an active set, sampled hub degrees, VGC, hierarchical buckets. **New (preprint, 2026-11-25): the same algorithm with Toggle Tree sets** (hierarchical bitmaps for the active set and frontiers): orkut 0.265 s vs Liu/PASGAL 0.435, Friendster 2.67 vs 3.14, about 2.0× geomean, 192 hyper-threads (jiang-2026-toggletree Table 4). Streamed: the h-index / locality iteration (SemiCore*, 8 B per node; Twitter 62 passes; wen-2016-semicore, khaouid-2015-kcore-pc, montresor-2013-distkcore). |
| Best implementation | R, orkut: Parallel-KCore 0.455 s, **ours 0.572 (1.26×)**, NetworKit 0.584, GBBS Julienne 0.860. Large graphs, ours (C, raw, best of 5): Friendster 9.60 s, twitter-sym 9.03 s at 16 threads; Liu reports Friendster 3.68 s and Twitter 2.72 s on 192 HT (scale check). |
| Memory | Parallel-KCore's code: ≥ 120 B per node of hash bags (inference, liu-2025-kcore); Toggle Tree: about 1 bit per node per set. Ours 1.04 GiB anon orkut, Parallel-KCore 2.40, GBBS 1.16; Friendster ours 16.11, Parallel-KCore 37.31 (exploratory). |
| Out of core | Ours: semi-external with random reads; orkut's 5,667 peeling subrounds make a streamed peel impractical. The h-index iteration streams with O(n) state and gives the same unique answer (primitives § 3). |
| Determinism | Core numbers unique. |
| Distance and why | 1.26× Parallel-KCore on orkut. Liu's Table 3 shows sampling and VGC change orkut by at most about 10%, so the gap is in the set and bucket structures, which Toggle Tree targets (inference). Large graphs unknown here; twitter-sym barely scales from 8 to 16 threads (9.71 → 9.03 s, C), which points at hub contention or round count (sota-2026-11 G1). |
| Cheapest experiment | Official Parallel-KCore and Toggle Tree (MIT) rows on orkut, twitter-sym and Friendster (P5); then a hierarchical-bitmap active set in a lab copy of `kcore.rs` (P6); for the streamed regime, SemiCore* pass counts (P8). |

## Triangles (not built; #51)

| Field | Content |
|---|---|
| Best algorithm | Degree-ordered forward + merge (merge beats hash 1.3–2.5×, shun-2015-triangles); LOTUS hub split on skewed graphs (no code released). |
| Best implementation | R, orkut: GAP 3.03 s, GBBS 3.44, NetworKit 13.57. |
| Our distance | No kernel. The lab's Friendster count was 67.5–75.8 s (sota-kernels). |
| Out of core | MGT's external listing maps onto the same forward-merge kernel as chunked passes over the oriented CSR (Θ(m/M) passes; 4–5 for Friendster at 2 GB, arithmetic; hu-2013-mgt). |
| Determinism | Integer counts: order-free; coefficients per node from integers. |
| Reference counts | lj 177,820,130; orkut 627,584,181 (shun-2015-triangles Table II); Friendster 4,173,724,142 (koohi-2022-lotus Table 4). |
| Cheapest experiment | Build #51 on the intersection primitive (merge, galloping threshold tested); compare with GAP on orkut and twitter-sym; LOTUS-style hub path only if the hub-edge share exceeds about 40%. |

## Biconnected components, articulation points, bridges (not built; portfolio rank 5)

| Field | Content |
|---|---|
| Best algorithm | FAST-BCC (PPoPP'23): spanning forest by connectivity, Euler tour, first/last/low/high tags by sparse-table RMQ, connectivity on an implicit skeleton; O(n) extra space. |
| Best implementation | FAST-BCC (MIT): orkut 0.103 s vs GBBS 0.158, sequential Hopcroft–Tarjan 3.14; USA road 0.336 vs GBBS 4.64 (192 hyper-threads; dong-2023-fastbcc Table 2). |
| Memory | About 8 arrays of n words plus the Euler tour (2n). Tarjan–Vishkin up to 11× more. |
| Out of core | Plausible: O(n) state plus connectivity passes (inference). |
| Determinism | The partition is unique; labels need a canonical post-pass. |
| Our distance | No kernel; 8 of 10 catalogs have it (catalogs.md). |
| Cheapest experiment | A bridges-only kernel on orkut and an OSM road against sequential Hopcroft–Tarjan, after WCC can output a spanning forest. |

## Cross-kernel notes

- **Huge pages.** Galois's 2 MB pages cut TLB misses 1.9–11.2× on Optane (gill-2020-optane);
  an A/B of THP always vs madvise on our CSR and state arrays costs minutes.
- **The Galois "1.6× over GBBS, 1.9× over GAP"** often quoted (sota-kernels § 2) was measured on
  Optane memory mode at 96 threads, not in DRAM (gill-2020-optane, Fig. 9).
- **Determinism costs, as published:** min-root union-find 0; deterministic BFS tree 1.07–1.17×
  at 64 hyper-threads (blelloch-2012-internaldet); priority update vs test-and-set BFS
  1.2–2.05× (shun-2013-priorityupdate); generic deterministic scheduling 2.4–4.2×
  (nguyen-2014-detgalois); order-free float summation ≥ 3× (demmel-2015-reprosum). None
  explains our 5.4× BFS gap; the third pass does (beamer-2015-gap).
