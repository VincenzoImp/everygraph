---
title: Graph statistics in the .eg file: counts the planner reads, written at build
milestone: F1 · Foundations
labels: type:spec, area:format, P0, risk:medium, size:M
---
**Goal.** Each `.eg` file holds a `graph.stats` section of counts about its adjacency, written by the build in the index pass. The registry's counted work and `explain` read it. Only counts that a reader uses are written.

**Context**
- The planner reads n, entries, data bytes, the longest list, directedness and whether in-lists exist (`planner::Graph`, `crates/everygraph-engine/src/planner/mod.rs` l. 121). Column statistics exist (`docs/spec/eg-columns.md` § 5). The degree profile is never stored ({{#m6-09-api-gaps}}).
- Why counts matter: a random-state kernel's cost depends on its state against the cache, which needs n and the degree shape; the per-entry cost of random-state kernels grew 11× from orkut to Friendster (r11 E3, `docs/research/review-2026-12/r11-architecture/experiments/e3.md`). Hub residency needs the entries above each degree (r5 T5). Partition-centric layouts need entries per node range (r2 counts, `docs/research/review-2026-12/r2-kernels/counts/`). Id locality (log-gap bits, packing factor) predicts the codec's bits (r5 T9).
- Graph numbers decide out-of-core choices on graphs outside the social family (r11 G1, `docs/research/review-2026-12/r11-architecture/experiments/g1-generality.md` § 3–6, exploratory): **entries per node** (the per-node stream cost; whether a flat index pays, {{#m7-08-query-performance}}) is a count the build knows. The largest component's share and the number of levels of BFS and k-core are not known at build; they come from stored results, in {{#f2-16-result-hints}}.
- The owner's rule: a planner input is a count that depends only on the graph and the operation, a rate measured during the run, or the budget (REPORT, "The owner's principles").
- REPORT § 6.2 leaves open which counts to keep: "keep only the counts the planner reads". The section is part of the `.eg` freeze ({{#m2-36-format-freeze}}).

**Design.** A small fixed record per adjacency (out, in, and the union where the build writes it), computed in the pass that writes the index, so it costs no extra pass:
- degree histogram in log2 buckets;
- number of lists and of entries above each power of two;
- self-loops and the largest pair multiplicity;
- bytes per section and per block;
- id locality: log-gap bits and the packing factor;
- entries per node range, at a fixed range size written in the record;
- entries per node over the whole adjacency (entries ÷ nodes, kept as two counts).

Each field in the specification names its reader (a registry formula, `explain`, the graph profile of {{#m6-09-api-gaps}}, a later residency rule). A field with no reader at the freeze is not written. The section is specified in `docs/spec/eg-container.md` or a new `docs/spec/eg-stats.md`, with its kind code; readers skip it if absent, and a file without it gets the counts from one pass over the index on open, bounded by the budget. `compact` keeps it.

**Acceptance criteria**
- [x] The specification of the section, each field with its reader
- [x] The build writes it in the index pass; the build's peak and bytes written change by no more than the record's size (counted in a test)
- [x] `verify --deep` recomputes every count from the adjacency and compares (a test with one damaged count)
- [x] The container fuzz target covers the section
- [x] A file without the section opens with the same degree counts as one with it (a test)
- The planner and `explain` reading the counts, a file without the section planning the same, and entries per node in the planner's graph view moved to {{#f1-07-planner-v2}}, now {{#f1-36-planner-v2-leftovers}}: the planner had another owner when this issue was built.
- [x] Tier-2 review (on-disk format)

