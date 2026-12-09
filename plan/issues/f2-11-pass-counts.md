---
title: Correct pass counts in every kernel's counted work, and one-pass streamed components by default
milestone: F2 · Engine on every machine
labels: type:feature, area:engine, P0, risk:low, size:S, lab-evidence
---
**Goal.** Each kernel's counted work (passes, bytes per pass) is what the kernel actually reads, on every graph family. Streamed components read the data once unless sampling is known to skip work.

**Context**
- Measured pass counts with direct reads, so bytes are exact (r11 E3; r11 G1, `docs/research/review-2026-12/r11-architecture/experiments/g1-generality.md` § 3, exploratory; seven graphs: web, road, Kronecker, a synthetic forest with no giant component):
  - PageRank: iterations + 1 on every graph with more than a few windows (21.00–21.01 data parts for 20 iterations). The counted work is now in the registry entry: `pagerank/entry.rs` counts the `strengths`, `loops` and `iterations` passes; whether that is iterations + 1 in each case is to be measured again.
  - Sampled components: 1.00–2.00 parts, set by the share of 4 MiB windows that hold a node outside the largest sampled component (sk-2005 1.036, kron25 1.45, forest26 and web-google 2.00). The cost model counts 2.
  - Streamed k-core: 12.5 (sk-2005) to 195 (roadNet-CA) parts, one per peeling round. Streamed BFS: 3–4 parts on low-diameter graphs, 78 on roadNet-CA, more than 708 on europe-osm (stopped unfinished after 120 s). BFS's entry declares `Times::Open("a level at a time")`; k-core's entry still declares `Times::exactly(1)` for its peeling.
- Components form. Streamed components sample when `entries ≥ 3 · nodes` (`components/entry.rs`, `Times::Between(1, 1 + sampled)`). One pass reads 1.000 part and the sampled form up to 2.001.
  - Directed out-lists: one pass wins (r2 C17 on twitter-2010; G1 § 4 on sk-2005: 0.51× of sampled with direct reads, 0.62× in RAM).
  - Symmetric lists with no giant component: one pass wins everywhere (forest26: 0.50–0.57×).
  - Symmetric lists with a giant component: sampling wins on twitter-sym (2.1×, C17) and is a near tie on sk-2005 (one pass 0.94×).
- After planner v2 the time model is gone; counted passes feed feasibility, the resident-share decision ({{#f2-14-planner-adaptation}}), the bytes of frontier kernels and their safety-net pass bound ({{#f2-15-frontier-out-of-core}}, {{#f1-07-planner-v2}}) and `explain`.

**Design.** The counted work lives in each registry entry ({{#f1-01-engine-registry}}) as formulas over the graph statistics ({{#f1-05-graph-stats}}). Convergence kernels give a maximum; the executor reports the real count (REPORT § 6.3).
- PageRank: iterations + 1.
- Components: **one pass by default.** The sampled form only on symmetric lists whose largest component is the giant, as the largest component share of {{#f2-16-result-hints}} states (from a stored result); when the share is unknown, one pass. The cut-off is one named constant in the entry, set from the matrix with its evidence. Counted passes: 1 for one pass; at most 2 for the sampled form.
- k-core, BFS and SSSP streamed: per level, the bytes of the active lists or of one scan, whichever is fewer ({{#f2-15-frontier-out-of-core}}). The entry declares an upper bound on bytes from the level hint ({{#f2-16-result-hints}}) when known, and a safety-net pass bound otherwise (stop streaming at the bound: in memory if it fits, else refuse with the smallest in-memory budget; {{#f1-07-planner-v2}}).

**Acceptance criteria**
- [ ] For every streamed kernel, a test on generated graphs compares the bytes read (counted by the source) with the entry's counted passes × data bytes; equal, or within a bound the entry states.
- [ ] PageRank's counted passes are iterations + 1, and the bytes read match on a graph of many windows (a test).
- [ ] Streamed components use one pass on directed out-lists, on symmetric lists with no stored share, and on symmetric lists without a giant; they sample only on symmetric lists with a stored giant share. Hashes equal across both forms; bytes per G1's table (a test per case, including a generated forest with no giant component).
- [ ] Road-graph case: on roadNet-CA, streamed k-core and BFS with no level hint declare a pass bound, not 1; with a level hint from a stored result their counted passes follow it (a test).
- [ ] `explain` shows the counted passes and, after the run, the real count.
- [ ] A level count for k-core that the graph and the operation fix: the synchronous peel rounds (each subround peels every node of induced degree at most `k` at once). It is an upper bound on the subrounds of every schedule. The subrounds of the queued peel depend on the schedule and undercount streamed reads 20–40× (roadnet-ca: 5–6 against 112 synchronous rounds; review of #561). (from {{#f2-16-result-hints}})
- [ ] BFS levels in practice: `bfs` results are not kept (`Schema::unstored`), so the level hint is unknown until BFS results, or their `hops`, are kept. Keep BFS's `hops`, or decide that the level hint comes only from k-core and components (from {{#f2-16-result-hints}})
- [ ] Where a pass count reads the lists or entries above a degree (`DegreeProfile::at_least`, written in `.stats`), the planner's view carries them; no formula reads them today (from {{#f1-36-planner-v2-leftovers}})
- [ ] A pass names the lists it reads, so the planner does not multiply directed PageRank's iterations, which read only the in-lists, by out + in data (about 2× too high on the test graph of PR #890)
- [ ] The stored giant share reaches the components kernel (`Counts`, `KernelInput`, with the planner) so symmetric lists with a giant sample again: until then one pass runs in RAM too, about 2.1× slower there (C17); memtest's `ops.rs` then exercises the form the product runs (the review of PR #890)

**Depends on** {{#f1-01-engine-registry}}, {{#f1-05-graph-stats}}
