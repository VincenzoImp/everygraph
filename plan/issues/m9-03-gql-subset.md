---
title: Read-only GQL / openCypher by bridging to an embedded engine
milestone: 0.x · Interfaces
labels: type:feature, area:query, P2, risk:high, size:L, later
---
**Goal.** Analysts who expect pattern matching can run read-only GQL or Cypher on an Everygraph graph, through an existing embedded engine, if users ask for it.

**Context**
- Building our own query engine (a parser, DataFusion for the relational operators, our operators for expansion) is not an option (decided 2026-11-26, `docs/research/sota-review-2026-11.md` S13; ADR 0021).
- Two candidates, read but not run:
  - **LadybugDB on Arrow CSR** (MIT, C++, Python wheel): mounts relationship tables from Arrow `indptr`/`indices` (`create_arrow_rel_table(..., layout="CSR")`), which {{#m6-03-arrow-interop}} lends. Risks: the path needed a nightly build in the vendor's notebook; in a symmetric graph mirrored rows count twice (LadybugDB issue #505), and our undirected adjacency stores both directions. LadybugDB needs `uint64` indices (r6 T1): the copy is about 29 GB for Friendster (arithmetic: 3.6 B entries × 8 B) and is a holder in the ledger (ADR 0021 as amended).
  - **Grafeo over a read-only `.eg` store** (Apache-2.0, Rust): a separate crate implements its `GraphStore` trait over an `.eg` file, with no copy. Risks: the trait is experimental through 0.6.x; one thread per query; a large dependency set.
- ISO GQL exists since 2024; SQL/PGQ was reverted from PostgreSQL 19 in 2026. Full conformance is not a goal.

**Design**
- Production practice: DuckPGQ and Kùzu-style embedded engines; we bridge, we do not build.
- First a demand check: count requests from {{#m8-09-feedback-loop}}. No spike without demand.
- Spike A (about 2 days): LadybugDB in Python mounts the Arrow CSR of lj and orkut and runs 1-hop, 2-hop, `shortestPath` and a triangle pattern. Zero copy checked by the process's anonymous memory before and after the mount; the `uint64` copy counted; answers checked against our traversal API.
- Spike B (about 3 days): a crate under `lab/` implements Grafeo's read-only `GraphStore` over an `.eg` file (required methods only) and runs the same queries in GQL and Cypher.
- Choose one engine from the spikes. A path is dropped when it needs a copy of the graph in the engine's own store beyond the counted Arrow CSR, or when its adapter grows past what a reviewer judges maintainable (the line count is recorded).
- What the bridge does not promise, written in the docs: D14 does not hold through an external engine; row order only under `ORDER BY`; no budget except our own materialization.

**Acceptance criteria**
- [ ] The demand count is recorded.
- [ ] Each spike's result: the four queries correct on orkut, the measured memory, the counted copy, and the adapter's line count, with times beside the same queries in our traversal API on the same host.
- [ ] A written choice of engine and a go/no-go before any product code. If go: LDBC SNB interactive short reads run correctly through the bridge.

**Depends on** {{#m8-09-feedback-loop}}, {{#m7-02-shortest-paths}}, {{#m6-03-arrow-interop}}
