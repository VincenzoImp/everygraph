---
title: Graphs beyond 2^32 nodes: a build with u64 node ids inside
milestone: 0.x · Scale
labels: type:feature, area:engine, P1, risk:medium, size:L, lab-evidence, later
---
**Goal.** Ingest and run kernels on graphs with more than 2^32 nodes (Software Heritage, Graph500 SCALE 33), with no regression for graphs below 2^32.

**Context**
- The owner's target scale (REPORT § 6.12): billions of nodes and hundreds of billions of edges on a workstation with 64–128 GB of RAM and 1–2 TB of disk. The path: segment lift (2^27, {{#f1-03-node-array}}) → u32 ids to 4.29 G nodes → **this issue** → node state on disk ({{#x-scale-02-external-node-state}}).
- Before 0.1 the public side already carries u64: results and Python columns in external ids or u64, the per-node array with a u64-capable index (r8 § 4 option 3; {{#f1-02-result-model}}, {{#f1-03-node-array}}). ADR 0003's "the id type is a type parameter from the start" never happened; the code has `NodeId(u32)` (r8 L10), and ADR 0003 is amended.
- u32 is everywhere inside: `NodeId(u32)`, `Source::nodes() -> u32`, lists `&[u32]`, the format's `nodes < 2^32`, ingest's `MAX_NODES` (r8 L9).
- u64 targets cost +71% (f64) to +87% (f32) on in-RAM PageRank in the lab (orkut, 32 threads, idle; ADR 0003). The gap codec is width-agnostic on disk (identical bits per edge with ids shifted by 2^33).
- Options (r8 § 4): a generic `NodeId` with two monomorphized builds (doubles code, pays the u64 cost on every decoded list); or partition-local u32 ids with a u64 base, the 2-D grid that also serves the fully external regime. Above 2^32 nodes an f32 state vector is at least 17 GB, so such graphs are mostly fully external anyway. G-Store's 2^16 tiles needed a 65 GB tile index at 2^33 vertices (`kumar-2016-gstore` § III-C): node ranges must be large or the cell index sparse.
- Reference frameworks pick the width at compile time (GBBS `GBBSEDGELONG`, GAP `int32_t`); GAP and GraphIt could not load wdc12 because of signed 32-bit ids (`gill-2020-optane` § 6.1). Graph500 requires at least 48 bits per vertex number.
- The WDC 2012 page graph (3.56 G nodes) is a near-limit u32 test (83% of 2^32), not a test above 2^32.

**Design**
- Production practice: Polars ships 32-bit and 64-bit index builds as separate wheels (r12 § 2.9); G-Store and GridGraph use partition-local ids.
- **The ADRs decide the form** (ADR 0003, ADR 0034; amended here on 2026-12-06 from "partition-local u32 ids with a u64 base", which they do not allow): node ids are u64 inside for graphs of 2^32 nodes or more, a change of the core's id type (`NodeId`), not partition-local u32 offsets with a base. The per-node array's index is already u64-capable (ADR 0034) and public ids are u64-capable from 0.1 (ADR 0003), which keeps the change small. Below 2^32 nodes the u32 build stays, unless the paired-round gate cannot tell a u64 build from it on the validation matrix (ADR 0003, "What would change our mind"); then one id width inside is simpler than two.
- The partition-local form (r8 § 4 option 2, the 2-D grid of G-Store and GridGraph) is an option only through an ADR amendment with a measurement; the grid artifact of {{#x-scale-02-external-node-state}} may still cut node ranges for its own reads, with u64 ids.
- The `.eg` format: a stored id column is u32 below 2^32 nodes and u64 otherwise (`docs/spec/eg-container.md` § 6); adjacency lists of a graph of 2^32 nodes or more store u64 targets under a feature bit; files below 2^32 are unchanged.
- Ingest: the dictionary and spill records widened where they carry global ids (`[local u16][item u32]` today).
- The acceptance graph: Graph500 Kronecker SCALE 33 (8.59 G node ids, 137 G edges), generated deterministically from a seed per chunk and streamed into the ingest (`graph500-2026-spec`, `funke-2019-kagen`), so nothing of 2.2 TB is stored as an edge list. Software Heritage only if its sizes are confirmed (a partial read, `coherence.md` § 6).

**Acceptance criteria**
- [ ] A graph with more than 2^32 nodes ingests and runs WCC and PageRank under a budget; the results match an independent u64 reference on a sample (oracle relation and certificates of the kernels).
- [ ] Graphs below 2^32 nodes: identical file bytes and result hashes before and after this change (test on the oracle and matrix graphs).
- [ ] An interleaved A/B of PageRank and WCC on orkut and Friendster before and after the change records the cost of u64 ids inside against the u32 build (exploratory).
- [ ] ADR 0003 records the measured cost of u64 ids inside (the interleaved A/B above) and whether two id widths stay.

**Depends on** {{#f1-03-node-array}}, {{#f1-02-result-model}}, {{#x-scale-01-ingest-at-scale}}, {{#rs-04-fully-external-form}}
