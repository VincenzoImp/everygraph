---
title: The graphs of the validation matrix: every family registered, fetched, ingested and verified
milestone: F1 · Foundations
labels: type:infra, area:bench, P0, risk:medium, size:L
---
**Goal.** Every graph family of the validation matrix is in the dataset registry, on disk, ingested by the product to a verified `.eg` file, and ready for {{#f1-09-validation-matrix}}. No default of the product rests on four social graphs.

**Context**
- Almost every ratio of the review comes from lj, orkut, twitter-sym and Friendster: symmetric, one giant component each. Never used: a web graph in crawl order, a road graph as a kernel input, a graph without a giant component, a bipartite, temporal or Kronecker graph, a tiny graph (REPORT § 2.2; `docs/research/review-2026-12/coherence.md` § 4).
- The registry (`datasets/datasets.toml`) has tier-2 entries for uk-2005, europe-osm and sx-stackoverflow (#5), and a synthetic bipartite only (`synth-bipartite-300x200`, l. 266–278: "No real bipartite graph"; #130, merged here). SNAP rows carry `unverified = ["licence"]` (audit `issues.md` § 6, #5).
- REPORT § 8.1 lists the families: social/skewed (lj, orkut, twitter-sym, Friendster); web in crawl order (web-google, uk-2005, the Web Data Commons 2012 host graph); road (roadNet-CA, europe-osm); bipartite (a real one); citation/DAG (cit-Patents, an OpenAlex extract); natural weights (an OpenStreetMap extract); Kronecker/R-MAT with swept skew; uniform random; lattice and path; many components with none giant. Sizes from 10^3 edges to 10^9 and above 2^27 nodes.
- The community objective and the API meaning of directed PageRank, WCC and SCC are settled in `docs/spec/graph-semantics.md`; this issue does not reopen them.

**Design.**
- Register every real dataset in `datasets/datasets.toml` with source, checksum and licence, checked against the rule "terms allow use by anyone"; resolve the `unverified` licences or mark the dataset local-only.
- Fetch them with `everygraph-bench fetch` under `$EVERYGRAPH_DATA` (raw files read-only).
- Synthetic families come from generators with a seed and a size parameter: the oracle's generators (`crates/everygraph-oracle/src/generators.rs`) where they exist; Kronecker/R-MAT with a skew parameter and the Graph500 parameters added if missing.
- Ingest each with the product (`everygraph ingest`) under `systemd-run --user --scope -p MemoryMax=… -p MemorySwapMax=0`, then `verify --deep`. A family the product cannot ingest is an issue, not a skip.
- Name the families and sizes that enter the calibration and validation subsets of {{#f1-09-validation-matrix}}.

**Acceptance criteria**
- [x] Each family of REPORT § 8.1 has at least one registered dataset or generator, with its licence checked
- [x] Each real dataset is fetched and verified (`everygraph-bench verify`); each `.eg` passes `verify --deep`
- [x] A table in `datasets/README.md`: family, dataset, nodes, edges, directed, weighted, components, `.eg` size
- [x] Each family-specific defect found while ingesting is filed as an issue

Not met when this issue closed: the families still missing from the matrix (a weighted OSM extract, the WDC host graph, OpenAlex, uk-2005 in crawl order) are a box of {{#f2-18-matrix-extensions}} (2026-12-06).
