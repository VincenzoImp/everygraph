---
title: Out-of-core query path: pinned offsets, frontier reads, point-to-point pruning
milestone: 0.2 · Queries and the live map
labels: type:feature, area:query, P1, risk:medium, size:L, lab-evidence, later
---
**Goal.** Point queries and paths stay useful when the graph is several times the budget.

**Context**
- Lab findings: a cold 4 KiB read costs about 55–90 µs at queue depth 1; pinning offsets removes one of two reads per neighbour access; prefetching the whole frontier cut an orkut 2-hop from 8.7 to 0.47 ms; under a 3 GiB cgroup on Friendster (15 GB) neighbours stayed at 105 µs p50 (lab, FINDINGS).
- `mmap` under eviction is 2–20× below direct reads (Crotty et al., CIDR 2022; about 2× with one SSD; review r1 T7).
- Bound-based pruning (Gem, SIGMOD 2026) is for point-to-point queries only; it moved here from m3-03 (review r1 T10).
- The block cache (`BlockCache` over a `ReadPool`) had no product caller and read more bytes than `MADV_RANDOM` for Leiden at equal memory; {{#f0-06-block-cache}} deleted it (ADR 0029 names the last commit that holds it). This issue uses per-phase `MADV_RANDOM`, and restores a cache only with an interleaved comparison at equal memory that shows fewer bytes read.
- Shortest path out of core: about 25 ms p50 on 10^8-edge graphs and 0.8 s on Friendster (lab, shared machine).

**Design.** Graph databases keep their index pinned and read records by direct I/O through a buffer pool (Neo4j page cache, Kùzu buffer manager); FlashGraph and Graphene sort the frontier and coalesce reads. Simplest form: offsets pinned in the ledger; a frontier read API on the sealed source that sorts and coalesces; direct reads; Gem-style pruning for point-to-point paths.

**Scope**
- [ ] Offsets pinned and reserved; adjacency read on demand with direct reads.
- [ ] A frontier-at-once read: sort, coalesce byte ranges through the Elias–Fano offsets, read in parallel.
- [ ] Gem's bound-based pruning for point-to-point paths ({{#m7-02-shortest-paths}}).
- [ ] The same path over a browser `ByteSource` for the browser tier ({{#m9-01-browser-tier}}).
- [ ] Limits stated in the docs, with a pointer to {{#m7-07-distance-index}}.

**Acceptance criteria**
- [ ] Results identical to in RAM for every query form (tests at two budgets).
- [ ] No OOM under `MemoryMax` below the graph's size; the no-OOM suite covers the query path.
- [ ] Cold p50 and p99 of neighbours, 2-hop and paths on orkut, twitter-2010 and Friendster, against the in-RAM path and against a mapped baseline, recorded with bytes read.

**Depends on** {{#m7-02-shortest-paths}}, {{#f1-04-source-seal}}, {{#f2-01-read-mode-residency}}
