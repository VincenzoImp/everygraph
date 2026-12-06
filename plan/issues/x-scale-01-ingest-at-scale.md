---
title: Ingest at 10^11 edges: external sort, bounded memory and scratch, parallel decompression
milestone: 0.x · Scale
labels: type:feature, area:ingest, P1, risk:high, size:L, later
---
**Goal.** Build the `.eg` file of a graph with hundreds of billions of edges on a workstation, within a memory budget and a scratch disk of about 1–2× the output, refusing before work when the disk cannot hold it.

**The scratch requirement**: the build's scratch stays within about 1–2× the size of the `.eg` it writes, with sorted runs written compressed. The bound itself moved to {{#g-01-datasets-ingest}} on 2026-12-06, because graph500-30 (17 B edges, about 0.5 TB of scratch today) needs it first; this issue holds it at 10^11 edges. On a 1–2 TB workstation the output of 10^11 edges (about 200 GB, arithmetic) then leaves room; today's 25–31 B per edge (2.5–3 TB) does not.

**Context**
- REPORT § 6.12: ingest at this scale needs an external sort, bounded memory and parallel decompression; it is not measured above Friendster (1.8 G edges).
- Scratch: 25.0–30.7 B written per edge on Friendster (m1-21); the WDC page graph would write about 3.2–4.0 TB for 128.7 G arcs (extrapolation from Friendster, r8 L17). Directed graphs with in-lists emit two items per row.
- Disk for the result (arithmetic, REPORT § 6.12): about 16 bits per arc on twitter-2010, so 10^11 edges need about 200 GB; web graphs in crawl order compress much better (Batch C measures sk-2005).
- A pure-Rust parallel gzip decoder matches rapidgzip at 16 workers (r5 T7). A stable scatter over a source-sorted CSR gives sorted in-lists with no per-list sort (r5 T22).
- {{#f0-07-ingest-ids}} compared today's id mapping (dictionary, minimal perfect hash) with a sort-based mapping as production loaders use. It decided: the dictionary stays (ADR 0008, 2026-12-05). The sort arm wrote 82–111 B of scratch per edge, because it writes every endpoint with its key. The dictionary's distinct-key pass writes about threads × distinct keys records: 22–58 B per edge on Friendster-shaped input (PR #620, exploratory). Routing keys to workers by hash before the tables (DuckDB's radix partitioning) gives about one record per key, about 1.4 B per edge (estimate). The product ingest is measured on Friendster in F2 ({{#f2-06-ingest-product}}).
- The ingest preflight and resume are {{#m2-13-preflight-resume}}.
- Published loader numbers do not measure our output contract (r5 T20): comparisons must build the same CSR, sorted and deduplicated.

**Design**
- Production practice: external merge sort with run files and a k-way merge (DuckDB's out-of-core sort, Spark's sort-based shuffle, webgraph-rs's `ParSortPairs`), with the run size from the budget.
- Sorted runs are written compressed: gaps between sorted keys in a variable-length code, so a run costs about what the output costs per edge. In-lists of a directed graph come from a stable scatter over the source-sorted output, not from a second sort of raw pairs.
- Every holder of the build (sort runs, dictionary, buffers) is reserved in the ledger; scratch bytes are counted from the input size and the build's per-edge bytes before work, and the preflight refuses if the scratch or the result cannot fit. Disk is a first-class limit: the plan shows the scratch it needs beside the memory.
- Parallel decompression of gzip input; WebGraph input through {{#m2-15-webgraph-feature}}.
- Generated inputs (Graph500 Kronecker, seeded per chunk) stream into the build without an edge-list file, for {{#m9-07-u64-ids-server-scale}}.
- Resume at run boundaries ({{#m2-13-preflight-resume}}).

**Acceptance criteria**
- [ ] A generated graph of more than 10^11 edges builds on this host under a stated budget and scratch; the peak (cgroup) stays under the budget and the scratch under its preflight figure (result file).
- [ ] The preflight refuses a build whose scratch does not fit, naming the bytes needed (test with a small scratch quota).
- [ ] Scratch written per edge and its ratio to the output on the 10^11-edge build, recorded; a ratio above about 2 has its cause and an issue (Friendster and graph500-30: {{#g-01-datasets-ingest}}).
- [ ] The file is byte-identical for every thread count and budget (test on graphs of the matrix).
- [ ] A like-for-like comparison of build time, peak and bytes written against webgraph-rs's build of the same graph into its own compressed form (same input, same threads) is recorded.
- [ ] The graph identity (`docs/spec/eg-container.md` § 6) is hashed while each bucket's records are in memory, not by reading `adjacency.out.data` back at commit; or the re-read is measured and kept. The re-read is an estimated 1.2–1.5 bytes per entry, so about 10^2 GB at 10^10–10^11 entries (estimate from the review of #432, PR #516). On com-livejournal the whole pass added 6% to `everygraph ingest` (exploratory, the same review). A group may span buckets and its entry offsets are known only once the buckets before it are finished, so this needs a running hasher carried across buckets in node order.

**Depends on** {{#f2-06-ingest-product}}, {{#m2-13-preflight-resume}}, {{#f1-03-node-array}}, {{#m8-08-release}}
