---
title: .eg decisions before the freeze: a logical graph identity computed at build, and how results are stored
milestone: F1 · Foundations
labels: type:spec, area:format, P0, risk:medium, size:M
---
**Goal.** Two `.eg` decisions that are expensive after the freeze are taken in F1, while files are still cheap to rewrite. The graph identity becomes a logical digest computed at build, so that a re-encoding of the same graph keeps every stored result and every map's `source.graph`. And the stored form of results is decided: Arrow columns with a column descriptor and a null rule, or today's EGRES values. The freeze act itself is {{#m2-36-format-freeze}}, in F5.

**Context**
- Today the identity is BLAKE3 over the hashes of the encoded sections that define the graph, property columns and the dictionary included (`docs/spec/eg-container.md` § 6, "Graph identity"). A codec change, a re-encode of chunked hub records ({{#m1-17-chunked-hub-records}}) or one added property column changes it, and every stored result and every map whose `source.graph` names it is orphaned (`docs/spec/egmap.md` § 2.2).
- Results use an encoding of their own (EGRES: four value types, no column descriptor, no node-id semantics, no null rule; `eg-container.md` § 6) beside the Arrow-compatible columns of kinds 7–9 (`docs/spec/eg-columns.md`). The result model ({{#f1-02-result-model}}, ADR 0033) needs typed columns over five domains, node ids among them, and its sparse rows need a rule for absent values.
- The freeze was planned in F1, yet its corpus is "written by the release candidate" and the product ingest that writes the format is not measured yet ({{#f2-06-ingest-product}}). So the decisions stay in F1 and the freeze act moves to F5.
- The build code it touches (`crates/everygraph-ingest/src/build/`) is also touched by {{#f0-07-ingest-ids}}: one owner at a time (CLAUDE.md § 6), and the identity is computed after the id mapping, so either order works.
- Production practice: Iceberg and Delta key snapshots by logical content and sequence numbers that survive rewrites, and mark a compaction as not changing data; Arrow IPC and Parquet carry a schema with each column's name, type and nullability.

**Design**
- **Identity.** A digest computed by the build over the logical graph, independent of its encoding: the node count, the directedness, the sorted lists in graph order (pairs and their events), and one digest per property column computed over its logical values. Readers do not recompute it; the build writes it into the graph's provenance, and `verify --deep` recomputes and compares. A re-encode (`compact`, a codec change, chunked hub records) keeps it.
- **Column digests through lineage.** A result names the column digests it read as inputs in its record (rule R8 of `eg-container.md` § 6), so a result that did not read a column is still served after that column changes, and one that did is found stale. The batch chain of segmented files (§ 6, § 13) starts from the new identity.
- **Results.** Decide, with a short A/B of read cost and an `rg` count of the readers each form needs: results stored as Arrow columns with a column descriptor (name, type, domain, node-id semantics) and a null rule, as kinds 7–9 already are, or EGRES extended with a descriptor. The default is the Arrow form, unless the A/B shows a cost; one encoding for columns is the simpler format. The choice is written into `eg-container.md` § 6 and ADR 0033; {{#f1-02-result-model}} builds it.
- Both decisions are written into `docs/spec/eg-container.md` (§ 6, § 12) and `docs/spec/egmap.md` § 2.2 (`source.graph`), with the readers (`tools/eg_container.py`, the Rust reader) and `verify` updated in the same pull request.

**Acceptance criteria**
- [x] The identity is computed at build and stored; `verify --deep` recomputes it; the same graph built raw and compressed, with and without chunked hub records, and after `compact`, has one identity (a test)
- [x] A changed property column changes that column's digest; a stored result that did not read it is still served, and one that did is reported stale (a test)
- [x] The results decision is in `eg-container.md` § 6 and ADR 0033, with the A/B in the pull request (exploratory)
- [x] `tools/eg_container.py` reads the new fields; the container fuzz target covers them
- [x] Tier-2 review (on-disk format)

