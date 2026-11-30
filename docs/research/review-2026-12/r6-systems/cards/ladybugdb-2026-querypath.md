---
id: ladybugdb-2026-querypath
title: "LadybugDB 0.23.1 query path (recursive joins, single-pair search, semi-masks)"
authors: LadybugDB contributors
year: 2026
venue: software
code: https://github.com/LadybugDB/ladybug @ ea5848c65e85c5fc5c746154dafdfec2945fc266 (MIT)
record: none
read: code
read_parts: [subagent: src/function/gds/bidirectional_sp.cpp:1-80, src/processor/operator/recursive_extend.cpp:255-330, src/function/gds/gds_utils.cpp:118-164, frontier_morsel.cpp, src/include/storage/table/csr_node_group.h:115-190, semi_masker.h, src/include/common/mask.h:41, roaring_mask.h:9,31]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
---
Read by a subagent (Opus, medium effort, 2026-11-30); items marked "checked" were re-read by me at the source.

**Problem and contract.** How LadybugDB answers k-hop and path queries over its native CSR.

**How it works.** A scan caches offsets and lengths for a vector of bound nodes and decodes the bit-packed CSR header in spans; random lookups use a header of size 1 (csr_node_group.h:137-170). Recursive joins run frontier iterations per source, then a vertex compute (recursive_extend.cpp:288-305). Without an input mask the operator first walks the visibility of every node: O(n) per query before any traversal (recursive_extend.cpp:255-269). Frontier morsel size is max(MIN, maxOffset / max(MIN_COUNT, threads²)) (frontier_morsel.cpp). Since 0.23.0 (PR #1573) SHORTEST and ALL SHORTEST between one pair first run a single-thread bidirectional search, which gives up past 2^16 scanned edges and falls back to the parallel one-sided search (bidirectional_sp.cpp:24-30; recursive_extend.cpp:293-298). Semi-join masks are Roaring bitmaps (roaring_mask.h; mask.h:41). One buffer pool; no operator spills (card `ladybugdb-2026`).

**Results.** No published point-query latencies. Our lab's 2,550 ms shortest path on lj (FINDINGS § F2, 0.22.3) predates the bidirectional search.

**Takeaways.** (1) A cheap single-thread bidirectional search with an edge budget, then a different strategy: a pattern for m7-02. (2) The O(n) per-query preamble is a cost our point queries must not have. (3) Roaring for sparse node masks (m7-04).

**Safe claims and do-not-claim.** Safe: "LadybugDB 0.23 caps its single-pair bidirectional search at 2^16 scanned edges before falling back (bidirectional_sp.cpp:24-30)". Do not claim the F2 shortest-path number for 0.23.

**Citation leads.** Chakraborty and Salihoğlu 2025; Kùzu CIDR 2023.

**Decision proposed.** experiment: E-r6-2 re-runs the query bar on 0.23.1.
