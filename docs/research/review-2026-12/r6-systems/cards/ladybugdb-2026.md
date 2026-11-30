---
id: ladybugdb-2026
title: LadybugDB (Kùzu fork) after 0.23.0, with its algo extension
authors: LadybugDB contributors (Kùzu Inc. originally)
year: 2026
venue: software
code: https://github.com/LadybugDB/ladybug @ ea5848c65e85c5fc5c746154dafdfec2945fc266 (2026-11-29, MIT); https://github.com/LadybugDB/extensions @ 3e6d45bba993dbcb0a2b80921b9fa5f544b44bb6 (2026-11-21, MIT)
fulltext: release notes v0.22.3, v0.23.0 (2026-11-25), v0.23.1 (2026-11-29) via `gh release view`
read: code
read_parts: [docs/icebug-disk.md (full), docs/design_arrow_csr_zero_copy.md:1-150, src/storage/table/ice_disk_rel_table.cpp:95-260, src/storage/table/arrow_rel_table.cpp:95-175, src/include/storage/buffer_manager/buffer_manager.h:1-140, spiller call sites, src/main/database.cpp:205-230, src/include/common/constants.h:55-56 and 80, src/include/storage/compression/compression.h:115-121, .github/workflows/ci-workflow.yml:375-415, build-extensions.yml:40-80; extensions/algo: CMakeLists.txt, cmake/download_icebug.cmake:1-60, src/function/gds_csr_bridge.cpp (full), gds_registry.cpp:1-80 and 280-300, page_rank.cpp:83-170 and 290-320, file list of src/function]
retrieved: 2026-11-30
area: r6-systems
record: none (software); Kùzu: CIDR 2023
cites: [icebug-2026, icebug-format-2026]
cited_by: [bugscope-2026, neug-2026]
---
**Problem and contract.** An embedded property-graph database with Cypher, inherited from
Kùzu (archived 2025-10). It targets query workloads (joins, paths, patterns) over
persistent storage, with Python, Rust, Node.js, Java and WASM bindings.

**How it works.**
- *Native storage.* Rel tables are CSR "node groups" with gaps for updates
  (`PACKED_CSR_DENSITY = 0.8`, constants.h:80; `csr_node_group.cpp`). Columns are
  compressed by integer bit-packing, constants and ALP for floats (compression.h:115-121).
- *Buffer manager.* A vmcache-style manager: frames in a reserved virtual-memory region,
  optimistic reads, a second-chance eviction queue (buffer_manager.h:31-140). The pool
  size is fixed at open: 80% of available system memory unless the user sets it
  (database.cpp:205-214; constants.h:56). The spiller is used only by bulk COPY
  (chunked_node_group.cpp:811-815, column_chunk_data.cpp:1096-1102). No query operator
  spills, as far as the call sites show.
- *External tables (0.23.0, PR #1456).* "icebug-disk": read-only Parquet files, `indptr`
  read whole into memory once, `indices` streamed by row group. A forward scan reads only
  the row groups that cover the bound nodes' range. A backward scan cannot be limited and
  reads all row groups (ice_disk_rel_table.cpp:122-180). "icebug-memory": Arrow arrays
  registered with `create_arrow_rel_table(..., layout="CSR")`. Both `indices` and
  `indptr` must be **UINT64**, or the table is refused (arrow_rel_table.cpp:158-172).
- *Arrow CSR out.* `query_as_arrow` can return a query's edges as a CSR. On a 0.75B-edge
  scan this took about 45 GB instead of 6.8 GB, because every thread's batch held a dense
  `indptr` over all source rows (design_arrow_csr_zero_copy.md § 1-2). The design doc
  proposes a sparse per-batch fix; I did not check whether it is merged.
- *Algorithms, two families* (extensions/algo):
  - Hand-written kernels on the Kùzu GDS frontier framework, which scans storage through
    the buffer manager: PAGE_RANK, WCC, SCC (two variants), k-core, Louvain (InMemGraph),
    spanning forest. PageRank sums each storage chunk of a node's neighbours and adds the
    chunk sum with a CAS loop on `atomic<double>` (page_rank.cpp:83-90, 136-160). The
    order of the chunk additions depends on the threads, so the low bits can vary for
    high-degree nodes. There is no dangling-mass term: rank = d × sum + (1 − d)/n
    (page_rank.cpp:171-195, 290-312).
  - GDS_* functions backed by Icebug (card `icebug-2026`), 18 rows in a registry
    (gds_registry.cpp:281-298): PageRank, PPR, Louvain, Leiden, Node2Vec, betweenness,
    degree, closeness, harmonic, Katz, eigenvector, core and parallel core, connected
    components, PLP, cut clustering, BFS distance, Steiner k-core. They get the graph
    from a `PROJECT_GRAPH` CSR pinned as Arrow (zero-copy when the change epoch still
    matches), or else from a scan of storage into an in-memory CSR (gds_csr_bridge.cpp:
    1-120). `GDS_PAGE_RANK` is undirected only and accepts `maxIterations` but ignores it
    (gds_registry.cpp:56-66).
- *Why the extension failed to load in lab/f2-python.* Our lab note says the 0.22.3
  extension "needs libnetworkit.so from a patched NetworKit (undefined symbol
  NetworKit::ParallelCoreDecomposition with pip networkit 11.2/11.3)"
  (lab/f2-python/scripts/engines/eng_ladybug.py:52-54). The code confirms the cause: the
  extension links the Icebug fork of NetworKit, not upstream NetworKit (CMakeLists.txt
  of algo; download_icebug.cmake, ICEBUG_VERSION 13.6), and Icebug in turn needs
  `libarrow.so.2600` (Arrow 26). v0.23.0 has the fix "pin conda libarrow to 25.x to
  unbreak algo extension load" (PR #1467), and its CI installs Arrow 26 from Apache's
  repository and asserts the SONAME (ci-workflow.yml:386-412). The ArcadeDB harness hit
  the same failure on macOS (`@rpath/libnetworkit.dylib`). Bugscope's README describes a
  third failure mode: a stale cached extension replayed from the WAL "bricks the file".
  Loading still depends on three binaries agreeing (liblbug, the extension, libnetworkit
  plus Arrow 26).

**Memory use (owner's emphasis 1).** One fixed pool (80% of RAM by default) for pages and
in-memory buffers. There are no steps and no adaptation per query. The GDS_* path
materializes a u64 CSR outside any budget (Arrow allocations), plus Icebug's working
arrays.

**Code structure (owner's emphasis 2).** Clear module boundaries: `storage/` (tables,
buffer manager), `processor/`, `function/gds/` (frontiers, `GDSUtils::run*Compute`,
gds_utils.h:13-33), and extensions in a separate repository. A native algorithm is an
`EdgeCompute` plus a `VertexCompute` class driven by the frontier loop. An Icebug
algorithm is one registry row built from a shape template (`makeNodeScoreFunc`,
`makePartitionFunc`, gds_generic_algo.h). Shapes that do not fit are "rejected at design
time" (gds_registry.cpp:15-17). This registry-of-shapes pattern is cheap to extend.

**Results, with their conditions.**
- NeuG's table (card `neug-2026`): ladybug 0.18.0 on com-friendster, PageRank 2,667 s,
  WCC 991 s, against NeuG 14.8 s and 0.95 s (EPYC 9T24, 64 threads). These are the
  native kernels; GDS_* did not exist in this form in 0.18.
- ArcadeDB's harness: BFS only (card `arcadedb-graphalytics-2026`).
- Our lab F2 (0.22.3, lj, 3 threads, warm): shortest path 2,550 ms, 2-hop 0.64 ms
  (FINDINGS § F2). Out of date per FINDINGS.
- Kim 2026 (0.18.1): 13× faster than ArcadeDB on a small analytical query suite.

**Limits.** No query-time spill. Arrow CSR only as uint64. GDS_* are in-RAM and inherit
Icebug's non-determinism. The algorithm extension is fragile to install. The project
releases quickly (0.20.0 to 0.23.1 in three months); behaviour moves.

**Takeaways for Everygraph.**
1. *m6-03 must change.* It plans `uint32` `indices` for the Arrow CSR. LadybugDB refuses
   anything but UINT64, and Icebug's GraphR stores `UInt64Array`. To mount our graph in
   either, the export must be uint64: 8 B per entry, a materialized copy on any storage,
   accounted in the budget. Offer both widths and say which consumer needs which. Cost:
   small. Test: mount orkut's export in LadybugDB 0.23.1; a uint32 export must be refused.
2. *m9-03 spike A is still feasible but costs a full uint64 copy.* For Friendster that is
   about 28.9 GB of `indices` plus 0.5 GB of `indptr` (arithmetic: 3.61 B × 8 B;
   65.6 M × 8 B), outside our budget once handed over. This weakens LadybugDB as our query
   engine for graphs near RAM size.
3. *Pattern: a registry of algorithm shapes*: one row per algorithm, input and output
   shapes shared. Relevant to r2's "cost of adding an algorithm".
4. *Do not adopt:* CAS-accumulated floating-point sums; the absent dangling term.

**Safe claims and do-not-claim.** Safe: "LadybugDB's Arrow CSR tables require UINT64 indices and indptr (arrow_rel_table.cpp:158-172)"; "its native PageRank has no dangling-mass term and adds chunk sums with CAS (page_rank.cpp)"; "in NeuG's table, ladybug 0.18.0 took 2,667 s for PageRank on Friendster". Do not claim: that LadybugDB 0.23.x cannot run algorithms (the fix is released; not run by us); any number for GDS_* (none published).

**Citation leads.** Kùzu CIDR 2023 (Feng et al.); Chakraborty and Salihoğlu, VLDB 2025 (arXiv 2508.19379) on frontier morsels; vmcache (Leis et al., SIGMOD 2023) behind the buffer manager; LadybugDB issue #505 (mirrored rows).

**Decision proposed.** experiment (m9-03 spike A with uint64 export; the version pin
recorded) and adopt takeaway 1 in m6-03.
