---
title: Graph statistics in the .eg file: counts the planner reads, written at build
milestone: F1 · Foundations
labels: type:spec, area:format, P0, risk:medium, size:M
---
**Goal.** Each `.eg` file holds a `graph.stats` section of counts about its adjacency, written by the build in the index pass. The registry's counted work and `explain` read it. Only counts that a reader uses are written.

**Context**
- The planner reads n, entries, data bytes, the longest list, directedness and whether in-lists exist (`planner::Graph`, `crates/everygraph-kernels/src/planner/mod.rs` l. 123). Column statistics exist (`docs/spec/eg-columns.md` § 5). The degree profile is never stored ({{#m6-09-api-gaps}}).
- Why counts matter: a random-state kernel's cost depends on its state against the cache, which needs n and the degree shape; the per-entry cost of random-state kernels grew 11× from orkut to Friendster (r11 E3, `docs/research/review-2026-12/r11-architecture/experiments/e3.md`). Hub residency needs the entries above each degree (r5 T5). Partition-centric layouts need entries per node range (r2 counts, `docs/research/review-2026-12/r2-kernels/counts/`). Id locality (log-gap bits, packing factor) predicts the codec's bits (r5 T9).
- Three graph numbers decide out-of-core choices on graphs outside the social family (r11 G1, `docs/research/review-2026-12/r11-architecture/experiments/g1-generality.md` § 3–6, exploratory): **entries per node** (the per-node stream cost; whether a flat index pays, {{#m7-08-query-performance}}); **the largest component's share** (whether sampled components skip work, {{#f2-11-pass-counts}}); and **the number of levels** of BFS and of k-core peeling (streamed, each level reads the data again: 3 to more than 708 data parts for BFS, 12–195 for k-core).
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

Two more numbers are not known at build. The planner's view of the graph takes them from stored results when they exist ({{#f1-02-result-model}}) and treats them as unknown otherwise; they are never guessed:
- **largest component share**: nodes of the largest component ÷ nodes, from a stored `components()` result of the same graph;
- **level hint**: the levels of a stored BFS result and the peeling rounds of a stored k-core result (run facts), the largest seen.

Each field in the specification names its reader (a registry formula, `explain`, the graph profile of {{#m6-09-api-gaps}}, a later residency rule). A field with no reader at the freeze is not written. The section is specified in `docs/spec/eg-container.md` or a new `docs/spec/eg-stats.md`, with its kind code; readers skip it if absent, and a file without it gets the counts from one pass over the index on open, bounded by the budget. `compact` keeps it.

**Acceptance criteria**
- [ ] The specification of the section, each field with its reader
- [ ] The build writes it in the index pass; the build's peak and bytes written change by no more than the record's size (counted in a test)
- [ ] `verify --deep` recomputes every count from the adjacency and compares (a test with one damaged count)
- [ ] The container fuzz target covers the section
- [ ] The planner and `explain` read the counts they need from it (counted in {{#f1-07-planner-v2}})
- [ ] A file without the section opens and plans the same as one with it (a test)
- [ ] Entries per node, the largest component share and the level hint reach the planner's graph view; with no stored components, BFS or k-core result the last two are "unknown", never 0 (a test on a road graph and on a graph with stored results)
- [ ] Tier-2 review (on-disk format)

**Depends on** {{#f1-02-result-model}}
