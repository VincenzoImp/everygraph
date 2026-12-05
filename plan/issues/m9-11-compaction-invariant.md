---
title: Segments: merging or compacting never changes a result or the file identity
milestone: 0.x · Dynamic
labels: type:feature, area:engine, P1, risk:medium, size:M, later
---
**Goal.** For a file built by appends, results depend on its batches, never on how they are stored: any merge or compaction gives the same result bits and keeps the file's identity and its stored results.

**Context**
- The promise is written (`design/DECISIONS.md`, the row on files built by appends; ADR 0028). No dynamic store or incremental system read makes it (`docs/research/sota-dynamic.md` § 5). It must be designed before any segment code ({{#m9-04-temporal-segments}}), because a per-node float reduction that follows run boundaries gives other bits after a merge.
- R1 (r9): the identity of a segmented file is a chain over its batches; a merge never changes it. Without R1, merging keeps the bits but loses every stored result.
- r9 § 8a adds: merges chosen by a deterministic policy, and "any merge order gives the same bytes" (A3) as a test.

**Design**
- Production practice: Iceberg and Delta Lake (compaction is `replace` / `dataChange = false` and keeps snapshot identity); LSMGraph's argument that a merged file holds the same data as its inputs.
- Per-node reductions over neighbours visit the canonical merged order (a k-way merge per list; most lists live in one run) or use order-independent sums (integer or fixed point, {{#m4-02-weights-resolution}}).
- Reduction blocks are node ranges that depend on the graph only, never on file blocks or runs (`docs/spec/eg-adjacency.md` § 4 as amended by ADR 0028, A2).
- Pair sums over all runs: a pair's sum is the exact sum of its events in every run, stored by the newest run that touches the pair (ADR 0028, S1); the whole graph's column statistics updated exactly from each run's accumulators, never by rescanning older runs, except `min` and `max` of superseded pair sums (S2; `docs/spec/graph-semantics.md` § 2.7, § 4.3).
- A merged run is byte-identical to the run an encoder writes for the same pairs, checked by `verify`.

**Acceptance criteria**
- [ ] Oracle graphs split into 1–5 runs at random cut points: hashes of PageRank, WCC and Leiden on the split file equal those on the merged file, at 1 and 32 threads (`docs/research/sota-dynamic.md` C3).
- [ ] Any merge order of the same runs gives the same bytes (A3) and the same identity `id_k` (R1) (property test).
- [ ] A stored result keyed by `id_k` is still found after a merge (test).
- [ ] The edge-map sources read a multi-run source without a code path per run count.

**Depends on** {{#m2-36-format-freeze}}, {{#f1-04-source-seal}}, {{#m8-08-release}}
