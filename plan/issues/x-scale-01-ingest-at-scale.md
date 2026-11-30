---
title: Ingest at 10^11 edges: external sort, bounded memory and scratch, parallel decompression
milestone: 0.x · Scale
labels: type:feature, area:ingest, P1, risk:high, size:L
---
**Goal.** Build the `.eg` file of a graph with hundreds of billions of edges on a workstation, within a memory budget and a stated scratch disk, refusing before work when the disk cannot hold it.

**Context**
- REPORT § 6.12: ingest at this scale needs an external sort, bounded memory and parallel decompression; it is not measured above Friendster (1.8 G edges).
- Scratch: 25.0–30.7 B written per edge on Friendster (m1-21); the WDC page graph would write about 3.2–4.0 TB for 128.7 G arcs (extrapolation from Friendster, r8 L17). Directed graphs with in-lists emit two items per row.
- Disk for the result (arithmetic, REPORT § 6.12): about 16 bits per arc on twitter-2010, so 10^11 edges need about 200 GB; web graphs in crawl order compress much better (Batch C measures sk-2005).
- A pure-Rust parallel gzip decoder matches rapidgzip at 16 workers (r5 T7). A stable scatter over a source-sorted CSR gives sorted in-lists with no per-list sort (r5 T22).
- F0 compares today's id mapping (dictionary, minimal perfect hash, scratch files, about 5 k lines) with a sort-based mapping as production loaders use, and keeps the simpler one that meets this path (REPORT § 6.13). The product ingest is measured on Friendster in F2 ({{#f2-06-ingest-product}}).
- The ingest preflight and resume are {{#m2-13-preflight-resume}}.
- Published loader numbers do not measure our output contract (r5 T20): comparisons must build the same CSR, sorted and deduplicated.

**Design**
- Production practice: external merge sort with run files and a k-way merge (DuckDB's out-of-core sort, Spark's sort-based shuffle, webgraph-rs's `ParSortPairs`), with the run size from the budget.
- Every holder of the build (sort runs, dictionary, buffers) is reserved in the ledger; scratch bytes are counted from the input size and the build's per-edge bytes before work, and the preflight refuses if the scratch or the result cannot fit.
- Parallel decompression of gzip input; WebGraph input through {{#m2-15-webgraph-feature}}.
- Generated inputs (Graph500 Kronecker, seeded per chunk) stream into the build without an edge-list file, for {{#m9-07-u64-ids-server-scale}}.
- Resume at run boundaries ({{#m2-13-preflight-resume}}).

**Acceptance criteria**
- [ ] A generated graph of more than 10^11 edges builds on this host under a stated budget and scratch; the peak (cgroup) stays under the budget and the scratch under its preflight figure (result file).
- [ ] The preflight refuses a build whose scratch does not fit, naming the bytes needed (test with a small scratch quota).
- [ ] The file is byte-identical for every thread count and budget (test on graphs of the matrix).
- [ ] A like-for-like comparison of build time, peak and bytes written against webgraph-rs's build of the same graph into its own compressed form (same input, same threads) is recorded.

**Depends on** {{#f2-06-ingest-product}}, {{#m2-13-preflight-resume}}, {{#f1-03-node-array}}, {{#m8-08-release}}
