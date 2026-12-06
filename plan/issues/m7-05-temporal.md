---
title: Temporal graphs: windows, two named clocks, interval edges and time buckets
milestone: 0.2 · Queries and the live map
labels: type:feature, area:query, P1, risk:medium, size:L, lab-evidence, later
---
**Goal.** Questions over time on event graphs: windows as views, aggregates per time bucket, activity series, with clear words for the two kinds of time.

**Context**
- Transactions, messages and follows are events in time. Lab: time-sorted lists make window scans 2–4× faster but lose sorted-merge intersection and binary-search `has_edge`; the canonical adjacency stays sorted by neighbour.
- Review r9 R5 (`docs/research/review-2026-12/r9-dynamic/synthesis.md`): two clocks, named. *Transaction time* = the batch (segment) number; *valid time* = the event-time column. "As of batch k" and `window(None, T)` are different questions; their combination is the audit query. Bitemporal models keep both (Rost 2021, Halawa 2021).
- Review r9 R7: reserve an end-time (or duration) role beside the time role for interval edges; a window keeps an interval edge that overlaps it; time buckets and rolling windows are half-open. The single window stays closed at both ends (approved decision, `docs/api-sketch.md` § 2.3).
- Segments and appends are {{#m9-04-temporal-segments}}'s (0.x · Dynamic).
- Zone maps for time are built by {{#m7-04-views}}.

**Design.** Raphtory and DuckDB's time functions: windows as filters, buckets half-open, the event-time column hot. No new storage.

The design note also settles the items r9 handed to this issue (`docs/research/review-2026-12/r9-dynamic/synthesis.md` § 6 and its summary for m7-05; 2026-12-06): event against persistent semantics (a window keeps the events inside it, the link-stream view; a retraction is an event whose meaning the view chooses, R6), and one time-sorted event permutation (4 or 8 bytes per event) shared by as-of sweeps, time-respecting paths, rolling windows and node histories, with its size and build time measured on a temporal sample (r9 E4); per-run partial results for many windows.

**Scope**
- [ ] `g.window(t0, t1)` as a view over the per-event time column through `.events` (ADR 0028), closed at both ends, a date meaning its whole day; each pair's multiplicity and sums recomputed from the kept events (`graph-semantics.md` § 6).
- [ ] `window()` on a graph without a time column, or read with `duplicates="sum"`, is `Unsupported` (2) with the way forward `duplicates="events"`; a start after the end is `ValueError` (2) (`graph-semantics.md` § 7; `api-sketch.md` § 2.13).
- [ ] Aggregates per half-open time bucket for a node, a pair or a community; temporal degree and activity series as Arrow tables.
- [ ] The end-time role reserved in `docs/spec/graph-semantics.md` § 2.6; a window keeps an overlapping interval edge.
- [ ] The two clocks named in the design note for segments and in `docs/api-sketch.md`.
- [ ] The design note decides event against persistent semantics and the one time-sorted permutation (r9 § 6, E4), with the permutation's size and build time measured (2026-12-06)
- [ ] ADR 0028's check on a temporal multigraph of the matrix: a window through the `.events` section against a scan of a per-entry event list, interleaved, beside what the kernels gain from pairs (moved from {{#f1-12-close}}, which ADR 0028 named and which holds no such check; the section's bits per pair in the build are {{#f2-06-ingest-product}}'s; 2026-12-06)

**Acceptance criteria**
- [ ] Window results equal a filtered rebuild of the input on the oracle corpus, with repeated pairs and loops.
- [ ] Bucket boundaries are half-open (tests at bucket edges).
- [ ] A recorded comparison: window PageRank on a 10% window of a temporal graph against the full graph, and against Raphtory's window on the same graph and threads.

**Depends on** {{#m7-04-views}}
