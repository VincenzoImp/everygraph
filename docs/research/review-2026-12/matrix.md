# Review of 2026-12: competitors × algorithms × resources

**Sources.** Availability comes from r6-systems § 2. Each row was read in code at the commit on its card ([C]), in a paper or on a vendor page ([P]), or by a helper and not re-checked ([S]). Our own numbers come from official result files on this host.

**Legend.** Y = available; P = planned; – = absent; ? = not checked; (a) = approximate only; **gap** = a cell we need and have no number for.

## 1. Algorithms

| System | PR | BFS | SSSP | WCC/SCC | k-core | TC/LCC | CDLP | Louvain/Leiden | Centrality | Layout | Query lang. | Source |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Everygraph today | Y | Y | Y (library) | Y/Y (SCC not in CLI) | Y | – | – | Leiden (library) | eigenvector (library) | lab | – | code [C] |
| Everygraph target 0.1 | Y | Y | Y | Y/Y | Y | Y | G track | Leiden Y | – (later: RRB, HyperBall) | Y (map) | – (later: bridge) | REPORT § 9 |
| NetworKit 11.3 | Y | Y | Y | Y/Y | Y | Y | PLP | PLM, ParallelLeiden | Y, (a) | MaxentStress, PivotMDS | – | [S, C] |
| Icebug 13.6 | Y | Y | Y | Y/Y | Y | Y | PLP | PLM, ParallelLeidenView | Y, (a) | as NetworKit | – | [C] |
| igraph 1.0 | Y | Y | Y | Y/Y | Y | Y | Y | Y/Y | Y | many | – | [S] |
| graph-tool 4.1 | Y | Y | Y | Y/Y | Y | Y | – | SBM | Y | sfdp | – | [S] |
| LAGraph / GraphBLAS 10 | Y | Y | Y | Y/Y (exp.) | Y (exp.) | Y | Y (exp.) | – | Y | – | – | [S] |
| Neo4j GDS 2026.11 | Y | Y | Y | Y/Y | Y | Y | Y | Y/Y | Y | – | Cypher | [S, C] |
| LadybugDB 0.23 + algo | Y | GDS_ | – | Y/Y | Y | – | PLP | Icebug's | GDS_ | – | Cypher | [C] |
| ArcadeDB 26.12 | Y | Y | Y | Y/Y | Y | Y/Y | Y | Louvain ("Leiden" = Louvain + split) | Y | – | SQL, Cypher | [C] |
| NeuG 0.3 GDS | Y | Y | Y | Y/– | Y | Y | Y | Y/Y | – | – | Cypher | [C, S] |
| GAP / GBBS | Y | Y | Y | Y/Y (GBBS) | GBBS Y | Y | – | – | GBBS some | – | – | code |
| clust-libreville-rs 0.1.1 | – | – | – | – | – | – | – | Leiden | – | – | – | r3 [C] |
| graphframes-rs | Y | – | MSSP | Y/– | – | – | – | – | – | – | DataFrame | [P] |
| DuckGQL | Y | Y | Y | Y/Y | – | Y | – | Louvain | closeness | – | GQL subset | [P] |
| FalkorDB (2026-11) | Y | Y | Y | Y/– | – | – | Y | – | Y | – | OpenCypher | [C] |
| Memgraph MAGE | Y | ? | ? | ? | ? | ? | ? | Louvain, Leiden | Y | – | Cypher | [C] |

## 2. Resources and guarantees

| System | Graph bytes per edge | In RAM | Out of core | Budgeted (plan or refuse) | Deterministic across threads | Source |
|---|---|---|---|---|---|---|
| Everygraph today | about 5.8 compressed (23.17 bits/entry × 2); 8 raw u32 | Y | semi-external PR and WCC (product, measured); BFS and k-core streamed (unmeasured); OOC Leiden lab only | Python: plan or refuse; CLI: no (D-16); D-01 | yes (D14 grid) | result files; audit |
| Everygraph target 0.1 | same, plus flat index 16 B/node and resident share by budget | Y | every 0.1 kernel semi-external; Leiden out of core; no fully external | exact feasibility; choice by profile; § 8.2 acceptance | yes, across threads, platforms, budgets and tiers | REPORT § 6 |
| NetworKit / Icebug | 16 + per-node vectors / 16 (u64 CSR) | Y | no | none | no (thread-id seeds) | [S, C] |
| igraph | 32 | Y | no | none | yes (single-threaded, seeded) | [S] |
| graph-tool | 32 | Y | no | none | no | [S] |
| LAGraph / GraphBLAS | 8–16 | Y | no | none | no for floats | [S] |
| Neo4j GDS | about 3.6 (EE) | Y | no | estimate range; refuses | per algorithm | [P] |
| LadybugDB | native bit-packed; 16 via Arrow | Y | storage via the buffer manager; GDS_ in RAM | fixed pool (80% of RAM) | no | [C] |
| ArcadeDB | 8 | Y | no | per-call heap budget; refuses | some by construction | [C] |
| NeuG | 8 | Y | mmap of its files | none | fixed seeds; no statement | [C, S] |
| graphframes-rs | Parquet on disk | – | yes, spills | DataFusion pool | not stated | [P] |
| DuckGQL | CSR pages in DuckDB | Y | pages evictable | DuckDB's | not stated | [P] |
| Research OOC (GraphMP, NXgraph, G-Store, ChunkGraph, TurboGraph++, Seraph) | own formats | – | yes | residency sized from the budget, no cost model | mostly not stated | r1 cards |
| clust-libreville-rs | in RAM | Y | no | none | yes, claimed and tested | r3 [C] |

## 3. Like-for-like numbers we have

All rows: this host, 16 threads, official, medians of 6 processes (each a median of 5 runs) unless said otherwise.

**Orkut, `bench/results/references/20261127T023349Z-2510b9c16c0a.jsonl`.** In-memory uncompressed arrays; GBBS maps its own binary; NetworKit is called from Python.

| Kernel | Everygraph | GAP | GBBS | Other | NetworKit |
|---|---|---|---|---|---|
| PageRank f64, 20 it. | 0.505 s | 0.456 | 0.502 | — | 2.74 |
| Components | 0.0181 | 0.0127 | 0.0344 | ConnectIt 0.0190 | 0.251 |
| Core numbers | 0.572 | — | 0.860 | Parallel-KCore 0.455 | 0.584 |
| BFS with parents | 0.0836 | 0.0156 | 0.0192 | PASGAL 0.0247 (distances) | — |
| SSSP f64 | 0.232 | 0.185 | — | — | — |
| SSSP integer | **gap** | 0.128 | — | PASGAL 0.227 | — |

**Orkut, the same file: community detection.** Settings differ per tool (iterations, stopping rule), so read these as positions, not ratios:

| Run | Time | Q |
|---|---|---|
| lab async Leiden | 2.52 s | 0.689–0.697 |
| lab deterministic | 5.23 s | 0.688 |
| GVE-Leiden f32 | 1.62 s | 0.645–0.650 |
| GVE-Leiden f64 | 1.89 s | 0.646 |
| NetworKit Leiden | 5.55 s | 0.662–0.680 |
| NetworKit Louvain | 6.08 s | 0.681–0.683 |

The product Leiden is a **gap**.

**Friendster, semi-external PageRank f32, 10 iterations,** `bench/results/semi-external/20261127T002845Z-2510b9c16c0a.jsonl`, against the in-heap run:
- official: 1.351× at 8 GiB, 1.443× at 4 GiB, 1.471× at 2 GiB;
- exploratory (r1 P1, P2): direct reads 1.07–1.11×.

**Components, default storage, `components-kcore/20261127T064455Z-3b3befb5cf63.jsonl`:** lj 0.0152 s, orkut 0.0137, twitter-sym 0.189, Friendster 0.476. There is no reference row on the larger graphs: **gap** (r2 P5).

**Cross-paper only, not like for like (scale checks):**
- GPOP on SNAP Friendster: 8.61 s for about 10 iterations, 2-socket Gold 6230R (CoroGraph Table 5), against our 34.67 s in RAM (f32, 10 it.).
- KedaGraph 107.74 s and LUMOS 352.83 s at 8 GB on an i7-4790, SSD; KedaGraph's graph nearly fits (r1 § 9).
- NeuG's table: ladybug 0.18.0 at 2,667 s (PR) and 991 s (WCC) on Friendster.
- graphframes-rs: about 41 min for WCC on twitter_mpi, 2 cores, 10 GB.

## 4. Gaps to fill

Run on this host unless said.

1. Icebug against ours, orkut and Friendster (E-r6-1, Batch C).
2. Same-host references on twitter-sym and Friendster: Parallel-KCore, Toggle Tree, PASGAL and GBBS SCC, Wasp, ConnectIt, GAP (r2 P5).
3. The product Leiden row in references.toml (#259).
4. Graphalytics datagen and graph500-22 rows (E-r6-3).
5. A budget comparison against graphframes-rs at 4, 8 and 16 GiB (E-r6-4).
6. LadybugDB 0.23.1 with the extension, and a u64 mount (E-r6-2).
7. Every row on a second machine shape (REPORT § 8.3) before any number is public.
