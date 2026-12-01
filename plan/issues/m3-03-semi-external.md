---
title: Semi-external streaming source with fixed memory
milestone: M3 · Engine and kernels
labels: type:feature, area:engine, P0, risk:medium, size:M, lab-evidence
---
**Closed by the review of 2026-12.** The built source stays; the rest moved:
- direct reads and their platform defaults: {{#f1-04-source-seal}}; a resident share chosen from measured rates: {{#f2-01-read-mode-residency}};
- streams of the in-lists and of the undirected projection: {{#f2-02-directed-streams}};
- SemiCore* (streamed core numbers): {{#f2-03-streamed-kcore}};
- bound-based pruning (Gem): point-to-point only (review r1 T10), so it moved to {{#m7-03-ooc-queries}};
- `io_uring`: dropped. A pread pool reached the drive's rate; more reads in flight changed nothing (review r1 P2).

**Built** (PR #254): the compressed stream (`Compressed::streamed` since {{#f0-01-sources}}), per-worker large reads, pinned offsets, on-demand reads of active lists, multi-pass reuse, alternating scan direction.

**Corrected tick.** "Buffered and direct modes chosen by the planner" was ticked with no code: no product path opens the data with direct reads; Python opens it buffered (`crates/everygraph-py/src/kernels.rs`, `FileSource::open`; audit D-07).

**Official misses, recorded** (`bench/results/semi-external/20261127T002845Z-2510b9c16c0a.jsonl`; audit D-08): Friendster PageRank under 2 GiB at 1.47× of in RAM against the 1.35× criterion; anonymous peak 1.70 GB against 1.6 GB; twitter-sym repeated scans raw ÷ compressed 1.87× against 4×. The review found the cause of the first: buffered reads. Direct reads gave 1.07–1.11× (exploratory, one kernel, one graph, this NVMe; review r1 P1, P2, E4).
