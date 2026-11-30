---
title: Correct pass counts in every kernel's counted work, and one-pass streamed components on directed out-lists
milestone: F2 · Engine on every machine
labels: area:engine, type:feature, P0, risk:low, size:S, lab-evidence
---
**Goal.** Each kernel's counted work (passes, bytes per pass) is what the kernel actually reads, and streamed components read the data once on every graph.

**Context**
- PageRank reads 11.005 data parts for 10 iterations; the cost model counts iterations + 2, and 2 passes for components (`crates/everygraph-kernels/src/planner/cost.rs`; review r1 T4, r11 E3; coherence § 2.1 row 3). These are counts, independent of the machine.
- Streamed components always sample (`crates/everygraph-kernels/src/run.rs`, `sample: true`). Experiment C17 (`docs/research/review-2026-12/r2-kernels/experiments/c17.md`, direct reads, so bytes are exact): on directed out-lists the sampled kernel reads 2.001 parts and the one-pass kernel 1.000; on symmetric lists both read 1.000 part. Rule: sample on symmetric lists, one pass on directed out-lists. The speed side rests on graphs with one giant component (coherence G7).
- After planner v2 the time model is gone; counted passes feed feasibility, the resident-share decision ({{#f2-01-read-mode-residency}}) and `explain`.

**Design.** The counted work lives in each registry entry ({{#f1-01-engine-registry}}) as formulas over the graph statistics ({{#f1-05-graph-stats}}). Convergence kernels give a maximum; the executor reports the real count (REPORT § 6.3).

**Acceptance criteria**
- [ ] For every streamed kernel, a test on generated graphs compares the bytes read (counted by the source) with the entry's counted passes × data bytes; equal, or within a bound the entry states.
- [ ] Streamed components on directed out-lists use the one-pass kernel; on symmetric lists they sample. Hashes unchanged; bytes per C17's table.
- [ ] A symmetric graph with many components and no giant one, from the matrix ({{#m1-10-graph-families}}), is measured both ways; the rule is kept or changed by the result, recorded.
- [ ] `explain` shows the counted passes and, after the run, the real count.

**Depends on** {{#f1-01-engine-registry}}, {{#f1-05-graph-stats}}
