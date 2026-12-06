---
title: Graphalytics datasets in the registry and built under a budget, graph500-30 included
milestone: G · Graphalytics
labels: type:infra, area:bench, P1, risk:high, size:L, later
---
**Goal.** Every dataset of the official Graphalytics set is in the dataset registry and becomes a `.eg` file on this host under a memory budget, with its reference outputs.

**Context**
- The registry has the Graphalytics test graphs, graph500-22 and dota-league (`datasets/datasets.toml`). The official set goes up to graph500-30: 447 M nodes with ids up to 2^30, about 17 B edges (`plan/issues/m8-11-graphalytics-eligibility.md`; sizes to be copied from the current specification, not from memory).
- Limits met at this size: the 2^27-node cap ({{#f1-03-node-array}}); the index as one allocation passes 1 GiB at about 0.57 B nodes (audit D-22; {{#m2-32-large-sections}}).
- Disk (arithmetic, an estimate): our codec takes about 16 bits per arc on twitter-2010 (REPORT § 6.12); graph500 is a Kronecker graph with little id locality, so its bits per arc are unknown until measured. The text input, the scratch of the build and the `.eg` must fit the host's free disk at the same time.
- Graphalytics input format: `.v`, `.e`, `.properties` files; weights for SSSP; directed and undirected sets.

**Design.** Production loaders that handle more data than memory sort externally in bounded runs and merge (DuckDB, Spark). Our build already spills by rounds (`crates/everygraph-ingest/src/build/`). This issue adds no new build path; it measures and fixes what fails at this size:
1. A reader for the Graphalytics files (or a documented conversion to the text reader's input).
2. Before the first large build, the preflight states the `.eg` size and the scratch as estimates from a measured bits-per-edge on graph500-26 or -27, and refuses when the drive cannot hold them.
3. Build each dataset under a stated `MemoryMax`, smallest first; record time, bytes, peak and output hash; fetch the reference outputs.

**Acceptance criteria**
- [ ] Every official dataset in `datasets/datasets.toml` with checksum, sizes, terms and the location of its reference outputs.
- [ ] Each dataset built under a budget below its in-memory build size; `verify --deep` accepts each file; build rows in a result file under `bench/results/`.
- [ ] graph500-30 built, or the failure recorded with its cause and an issue.
- [ ] Bits per edge per dataset recorded, measured.
- [ ] The build's scratch is bounded before graph500-30 runs: it stays within about 1–2× the size of the `.eg` it writes, with sorted runs written compressed (gap-coded, as webgraph-rs writes the batches of `ParSortPairs`). Today's 25–31 B written per edge (Friendster, m1-21) is about 0.5 TB for graph500-30's 17 B edges (arithmetic), more than this host can spare beside the input and the output. Scratch written per edge and its ratio to the output recorded on Friendster and graph500-30; a ratio above about 2 has its cause and an issue (moved from {{#x-scale-01-ingest-at-scale}}, 2026-12-06)

**Depends on** {{#f1-03-node-array}}, {{#m2-32-large-sections}}, {{#f2-06-ingest-product}}
