---
title: Validation matrix: views against their parent, sweeps of fixed constants, a slow drive that also throttles mapped reads
milestone: F2 · Engine on every machine
labels: type:infra, area:bench, P2, risk:low, size:M
---
**Goal.** The matrix checks the three things the first harness could not.

**Context.** Proposed by {{#f1-09-validation-matrix}} (PR #522): no planner path plans a view yet, so "a view never needs more than its parent" (ADR 0030) is untested; fixed constants (segment, block, window, grain) have no product override, so "a constant is accepted only where the result is flat across the matrix" cannot be checked; the slow-drive limiter throttles positional reads only, so a mapped plan reads a warm page cache and slow-drive ratios against it are not fair (roadnet-ca k-core streamed at 127–150× the mapped plan).

The default-budget cells and the two thread rules of the planner moved to {{#f2-42-planner-evidence}} (2026-12-06).

**Acceptance criteria**
- [ ] The `scale` subset (path-29, uniform-29, rmat-29; PR #551) is re-run after PR #546: PageRank at exactly its smallest budget was OOM-killed on uniform-29 and rmat-29 before the process-wide ledger; the cells pass or each failure has an issue.
- [ ] The matrix report pairs regret by round (the paired-round statistics of #529), not an unpaired bootstrap.
- [ ] A matrix cell plans and runs a view and checks its memory against its parent's.
- [ ] A sweep varies each fixed constant through a bench-only override and reports whether the result is flat across the validation subset.
- [ ] The slow-drive shape throttles mapped reads too (or evicts the file before each mapped run), and the report says which.
- [ ] `TASK_WORDS` (and `SPARSE_WORDS`, `crates/everygraph-kernels/src/edge_map/node.rs`) measured on the matrix: BFS (`Plan::frontier_set`) on road (roadNet-CA, europe-osm), social (orkut) and web graphs at 1 and 16 threads, `TASK_WORDS` in {8, 16, 32, 64}, instructions and cycles per level, interleaved; the value kept only where the result is flat (provisional on one round on roadNet-CA on a loaded host, PR #697).
- [ ] Every registry operation is a matrix operation: `bench/matrix.toml` runs only pagerank, wcc, kcore and degrees, while the exit of F2 and REPORT § 8.2 need every 0.1 operation in every cell. BFS, SSSP, strong components, triangles and LCC, CDLP and Leiden are added; from now on, each pull request that exposes an operation adds its matrix operation (2026-12-06, plan coverage audit).
- [ ] The graph families REPORT § 8.1 names and the matrix lacks: a weighted OSM extract (so SSSP has cells), the WDC host graph, OpenAlex, and uk-2005 in crawl order (ingested by {{#f2-45-bvgraph-import}}). Each registered with its licence, built under a budget and passing `verify --deep`; {{#m1-10-graph-families}} closed with "every family" not met.

**Depends on** {{#f1-09-validation-matrix}}, {{#f2-45-bvgraph-import}}
