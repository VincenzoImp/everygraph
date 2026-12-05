---
title: Server-class scale-up: many cores, NUMA, several drives, and the whole map pipeline
milestone: 0.x · Scale
labels: type:feature, area:engine, P1, risk:medium, size:L, later
---
**Goal.** Everygraph makes good use of a large machine (64–128 cores, several NUMA nodes, several drives), for the kernels, Leiden and the whole map pipeline, with the same bits as on a laptop. This issue owns NUMA placement and huge pages.

**Context**
- No run has used more than 32 threads; nothing is NUMA-aware (no `mbind`, `set_mempolicy` or `MADV_HUGEPAGE` in `crates/*/src`; r8 L11). Not testable on this host (one socket); REPORT § 4.8, § 11 item 8: papers only.
- r8 § 3: interleave beats NUMA-aware partitioning except for long dense kernels on 4 or more nodes; GBBS scaled to 72 cores with `numactl -i all` alone; replicate read-only arrays only on weak links. Placement is a field of the per-node array type; {{#f1-03-node-array}} gives it one value, first touch (ADR 0034). This issue adds interleaved and replicated read-only placement and huge pages.
- Limits that appear at this scale (r8 § 1): readers hold a hub-sized buffer per thread, about 100 GB at 128 threads (L7; {{#m7-11-stream-list-part}}); Leiden's peak grows with threads (L8; {{#m4-19-leiden-thread-budget}}); one file on one device (L12).
- Rented servers need the owner's payment (REPORT § 10 item 1: once, for about a day, after F2).

**Design**
- Production practice: DuckDB and Umbra's morsel scheduling with NUMA-local preference (`leis-2014-morsel`); `numactl` interleave as the default of GBBS runs.
- The per-node array gains interleaved and replicated read-only placement (`mbind`, `set_mempolicy`), and huge pages asked for and allocated first (`MADV_HUGEPAGE` or explicit huge-page maps through the page backend), falling back to normal pages; the ledger counts the rounding.
- The planner chooses placement from the kernel's access pattern in the registry and prints it in `explain`: interleave by default on more than one NUMA node; replicate the pull source vector only when the budget holds one copy per node.
- Worker threads pinned per node for long runs; the docs tell users to turn automatic NUMA balancing off or set an explicit policy.
- A striped volume is one device; a per-device read queue only if an A/B shows the stripe loses (L12).
- Experiments on one rented day (r8 E4, E5): huge pages under a budget; interleave against first touch against a replicated source vector for PageRank, BFS and WCC at 16–128 threads, with a single-thread COST baseline.

**Acceptance criteria**
- [ ] Strong and weak scaling of the kernels, Leiden and the map pipeline at 16, 32, 64 and 128 threads on the rented server, with parallel efficiency and memory bandwidth, in result files.
- [ ] The same result hashes at every thread count and placement (test run on the server).
- [ ] The whole map pipeline (ingest → hierarchy → layout → tiles) on a graph of at least 10^10 edges, with time, peak, bytes read and artifact size recorded; serial phases named and measured.
- [ ] Placement settings are applied (a Linux test reads the policy back with `get_mempolicy`, runnable on one socket); huge-page rounding is counted (a test with a forced huge-page size).
- [ ] Each placement default and the huge-page default are kept only where the matrix result is flat across the settings tried, else they come from counts (REPORT § 8.1).

**Depends on** {{#f1-03-node-array}}, {{#m9-07-u64-ids-server-scale}}, {{#m5-03-tile-builder}}, {{#m4-19-leiden-thread-budget}}

**Needs the owner's hands.** Payment for the rented servers.
