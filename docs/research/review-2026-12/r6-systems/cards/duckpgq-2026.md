---
id: duckpgq-2026
title: "DuckPGQ extension on the DuckDB 2.0 line"
authors: Daniël ten Wolde and contributors
year: 2026
venue: software
code: https://github.com/cwida/duckpgq-extension @ a0f9bf366f9c6122af2db426c03e319b7c43a05b (MIT)
record: none
read: code
read_parts: [subagent: README, docs/SQLPGQ_CONFORMANCE.md, docs/FACTORIZED_JOINS.md, compressed_sparse_row.hpp:20-50, shortest_path.cpp:76-100 and 262-310, iterativelength_bidirectional.cpp:60-90, match.cpp:777-786 and 1003; checked by me: shortest_path.cpp:80-85 and duckpgq_utils.hpp:12]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
---
Read by a subagent (Opus, medium effort, 2026-11-30); items marked "checked" were re-read by me at the source.

**Problem and contract.** SQL/PGQ (`GRAPH_TABLE`) for DuckDB; "a research project and a work in progress" (README). The parser is now a DuckDB GrammarExtension.

**How it works.** A CSR is built per query from tables, int64 (`atomic<int64_t>* v`, `vector<int64_t> e`, edge ids): 16 B per entry with edge ids (compressed_sparse_row.hpp:25-45). Path finding is MS-BFS with 512 lanes. Unbounded ANY SHORTEST calls `shortestpath()` (match.cpp:786), which allocates, per call, `parents_v` and `parents_e` as v_size × 512 × 8 B each, plus three bitsets of 512 bits per node (shortest_path.cpp:80-85, checked; LANE_LIMIT 512 at duckpgq_utils.hpp:12, checked): about 8 KiB per node, about 39.7 GB on lj (4.85 M nodes) [E]. The bounded form uses O(n) arrays with a memory check (shortest_path.cpp:272-297). ANY SHORTEST ties: "whichever path the BFS reaches first; not stable across runs" (conformance doc). TRAIL, SIMPLE, ACYCLIC, ALL SHORTEST and SHORTEST k parse but are not implemented; label disjunction (mandatory) is missing. A factorized-join rewrite turns count(*) over n:m joins into sums of degree products (Groß, ten Wolde, Boncz, CIDR 2025).

**Results.** Our lab F2: out of memory above 6 GB on lj shortest path (1.3.2). The allocation above explains it (inference from code, not run).

**Takeaways.** m7-06's re-run must expect the same failure for unbounded paths and must test the bounded functions; record the DuckDB pin and the extension commit.

**Safe claims and do-not-claim.** Safe: "DuckPGQ's unbounded shortest path allocates 512 parent slots per node per call (shortest_path.cpp:84-85)". Do not claim it is the measured cause of our lab's OOM: inferred.

**Citation leads.** Groß, ten Wolde, Boncz, CIDR 2025 (factorized joins); DuckPGQ CIDR 2023.

**Decision proposed.** experiment (m7-06 re-run, with bounded and unbounded forms).
