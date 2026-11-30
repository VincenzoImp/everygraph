---
id: gbbs-2026-layout
title: GBBS repository layout — one directory per algorithm, shared primitives, no registry
authors: Laxman Dhulipala, Guy Blelloch, Julian Shun and contributors
year: 2026
venue: software
code: https://github.com/ParAlg/gbbs @ dbd1dcad582c0a316c5ba0d5524319d596dd82da (MIT)
record: https://github.com/ParAlg/gbbs @ dbd1dcad582c0a316c5ba0d5524319d596dd82da
read: code
read_parts: [tree of benchmarks/ and gbbs/, gbbs/benchmark.h:103-184, gbbs/interface.h:1-60, benchmarks/KCore/JulienneDBS17/{KCore.cc, KCore.h (outline), BUILD, unit_tests/*} (line counts), benchmarks/Connectivity/ (listing)]
retrieved: 2026-11-30
area: r11-architecture
cites: [dhulipala-2018-gbbs (r2-kernels)]
cited_by: []
---
**Problem and contract.** A suite of parallel graph algorithms on one framework
(edgeMap, vertexSubset, buckets, histograms) over raw or compressed graphs (Ligra+). Each
algorithm is a benchmark binary. The framework itself is carded by r2-kernels; this
card covers only how the code is organized and what adding an algorithm costs.

**How it works.**
- Layout: `benchmarks/<Problem>/<Algorithm>/` holds a header with the algorithm, a short
  runner, a Bazel `BUILD` file and `unit_tests/`. The shared primitives live in `gbbs/`
  (`interface.h`, `edge_map_*.h`, `bucket.h`, `julienne.h`, `vertex_subset.h`,
  `intersect.h`, `contract.h`).
- No registry: the runner ends with a macro, `generate_symmetric_main(KCore_runner,
  false)` (`KCore.cc`), that expands into a `main` reading the flags `-s -c -m -b
  -rounds` and loading the graph in the asked form (`benchmark.h:103-184`). The
  algorithm is a template over the graph type, so raw, compressed and memory-mapped
  inputs share one body.
- One problem, several strategies, by folder: `Connectivity/` holds 9 algorithms
  (`BFSCC`, `ConnectIt`, `LabelPropagation`, `LiuTarjan`, `ShiloachVishkin`,
  `SimpleUnionAsync`, `UnionFind`, `WorkEfficientSDB14`) with a shared `common.h`;
  `SpanningForest/` 7, `ApproximateDensestSubgraph/` 3. 46 algorithm directories in all,
  57 `BUILD` files. The user, not a planner, picks the strategy.
- Cost of one algorithm, measured on k-core: `KCore.h` 254 lines, `KCore.cc` 70 (mostly
  printing parameters and timing), `BUILD` 20, test 40 + 19 lines of `BUILD`.

**Results, with their conditions.** Counts above (`wc -l`, `find`). No measurement of
speed in this card.

**Limits.** No memory budget, no plan, no result model beyond what each runner prints; no
shared dispatch, so a library user calls templates directly. The flags are parsed per
binary.

**Takeaways for Everygraph.**
- The marginal cost of one GBBS algorithm is about 400 lines in one directory, with no
  edit to any shared file. Everygraph's k-core cost 695 kernel lines plus 381 of a new
  primitive, and its wiring touches about 8 shared files (synthesis, design note 2). The
  difference is the wiring, not the kernel.
- "One contract, several strategies" works in GBBS as a folder convention plus a shared
  check. Everygraph needs it only when a second real strategy exists (WCC: Afforest
  against ConnectIt sampling).
- What not to copy: a binary per algorithm and per-binary flag parsing. Everygraph's
  users call one engine with a plan and a budget.

**Safe claims and do-not-claim.** Safe: "GBBS adds an algorithm as one directory with no
shared-file edit; k-core is about 400 lines in all (@ dbd1dca)." Do not claim that GBBS
has a planner, a registry or memory accounting.

**Citation leads.** Dhulipala, Blelloch, Shun, "Theoretically efficient parallel graph
algorithms can be fast and scalable" (SPAA 2018; TOPC 2021): r2-kernels. Ligra (PPoPP
2013), Julienne (SPAA 2017): r2-kernels.

**Decision proposed.** adopt the principle (an algorithm lives in one place and does not
edit shared dispatch files); reject the binary-per-algorithm form.
