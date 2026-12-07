---
title: Triangle counting and clustering coefficients
milestone: F2 · Engine on every machine
labels: type:feature, area:algorithms, P1, risk:low, size:M, lab-evidence
---
**Goal.** Exact triangle counts (global and per node), local clustering coefficients (undirected, and directed by the LDBC Graphalytics definition) and transitivity, as registry operations, built on a sorted-list intersection primitive.

**Context**
- Triangles and LCC are the first catalog gap users meet (review r2 T13) and Graphalytics needs LCC (REPORT § 9.2). No kernel exists; the kernels crate doc names one anyway (audit D-13).
- Design from review r2 T15: degree-ordered forward adjacency with merge intersection. Lab, idle: orkut 2.51 s at 16 threads, 1.46 s at 32; the one kernel that clearly gains from SMT.
- Intersection is primitive 5 of REPORT § 6.4; it lands with its first two users (triangle count and LCC).
- Semantics: `docs/spec/graph-semantics.md` § 5.3, § 5.4 (S3, S4): kept loops are not triangles and not in the degree of the coefficients; `c(v) = 2·T(v)/(k'(k' − 1))` with `k' = |N(v) \ {v}|`, 0 when k' < 2; `τ = Σ T(v) / Σ k'(k' − 1)/2`. Directed LCC: the neighbourhood is the union of in- and out-neighbours, the count is of arcs among them, on the in-adjacency ({{#m2-11-in-adjacency}}).
- Review r5 T10: permute node ids in tests, since degree ordering can hide an id-order bug.

**Design.** As GAP and GBBS: orient each edge from lower to higher (degree, id), keep the forward adjacency as a derived representation reserved in the ledger, intersect sorted lists by merge. Ours, not theirs: galloping for skewed pairs, past a provisional ratio (`SKEW` in `triangles.rs`) that {{#f2-05-kernel-gaps}} validates on the matrix. The forward adjacency is built under the budget; if it does not fit, the plan refuses with the smallest budget. The bounded-memory chunked path for data larger than the budget is {{#g-03-lcc-past-ram}}'s.

**Acceptance criteria**
- [x] Global counts equal published values on lj, orkut and Friendster (look them up; the lab's 177,820,130, 627,584,181 and 4,173,724,142 are unverified).
- [x] Per-node counts, LCC and transitivity equal NetworkX on the oracle corpus, with loops kept and dropped, and under a random permutation of ids.
- [x] Directed LCC equals the Graphalytics reference outputs on the LDBC test graphs (`everygraph-oracle ldbc`).
- [x] Hashes identical at 1, 3 and 16 threads and two budgets (determinism grid).
- [x] A metamorphic relation (R3, R4 of {{#m3-16-metamorphic-oracle}}) and a certificate for the count.
- [x] A like-for-like comparison with GAP TC and GBBS on orkut and twitter-sym at 16 threads, recorded. — moved to {{#f2-99-close}} (audit of 2026-12-07)

**Result (PR #638, follow-up of its review).** Global counts through `eg.open(…).triangles()` equal SNAP's: lj 177,820,130, orkut 627,584,181, Friendster 4,173,724,142 (under `MemoryMax=10G`, `memory='10GB'`: planned peak 9.18 GB, ledger peak 8.80 GB; 166 s at 16 threads on a loaded host, exploratory). The comparison with GAP and GBBS is exploratory on orkut only; twitter-sym (`tc-eg`, `tc-gap`, `tc-gbbs`) is in the F2 official window ({{#m3-12-perf-tracking}}).

**Depends on** {{#f1-01-engine-registry}}, {{#f1-03-node-array}}, {{#f0-05-frontier-primitive}}
