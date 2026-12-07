---
title: In-adjacency for directed graphs as a derived artifact
milestone: M2 · Format and ingest
labels: type:feature, area:format, P1, risk:low, size:S, lab-evidence
---
**Why.** In-neighbors, SCC, pull-based PageRank on directed graphs and directed bidirectional BFS need the transpose. Lab: parallel transpose of twitter-2010 (1.47 B arcs) in 12.3 s at 32 threads; raw cost +4.23 B/arc; compressed in-adjacency 15.94 bits/arc on twitter-2010, encoded in 0.99 s at 16 threads (#118).

**Scope**
- [x] Parallel transpose (count, prefix, scatter, per-list sort) writing the standard compressed format
- [x] When the out-adjacency has a `.events` section, the in-adjacency gets its own (`<name>.events` beside its index and data, kind 5, index flag bit 1), with equal `events` and the same per-event order as the out-adjacency (ADR 0028; `docs/spec/eg-adjacency.md` § 3.1, § 5)
- [x] Out-of-core variant through the bucket machinery of {{#m2-08-csr-build}}
- [x] Stored as a derived section, built at ingest for directed inputs by default and skippable
- [x] ~~Edge-id column so properties resolve from either direction~~ — moved to {{#m2-10-property-columns}} ("the in-adjacency also carries the edge id"): the build carries no edge column yet, so there is nothing to resolve — moved to {{#f2-43-parquet-arrow-rest}} (audit of 2026-12-07)

**Acceptance**
- ~~twitter-2010 transpose ≤ 15 s at 16 threads in RAM~~ — the review of 2026-12 drops numeric targets; the transpose time is measured against the best known build in {{#f2-06-ingest-product}}
- For every arc (u,v) in the out-adjacency, v's in-list contains u (verified by {{#m2-14-verify}})

**Depends on** {{#m2-08-csr-build}}
