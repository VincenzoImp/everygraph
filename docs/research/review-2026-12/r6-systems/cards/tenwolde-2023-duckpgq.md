---
id: tenwolde-2023-duckpgq
title: "DuckPGQ: Efficient Property Graph Queries in an analytical RDBMS"
authors: Daniel ten Wolde, Tavneet Singh, Gábor Szárnyas, Peter Boncz
year: 2023
venue: CIDR 2023
fulltext: https://www.cidrdb.org/cidr2023/papers/p66-wolde.pdf
local: /home/tux/graphlab/papers/r6-systems/round3/duckpgq-cidr23.pdf sha256:301446161a23e479902ed9d7371202f28ec498feb8d8135fff5957bd6274e219
record: CIDR 2023 proceedings PDF (CC BY 4.0); not found in OpenAlex by title on 2026-11-30
read: full
read_parts: [§1-5, Listings 1-2, Table 1, Figs. 1-3]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: [chakraborty-2025-recursive, gross-2025-factorization]
---
**Problem and contract.** SQL/PGQ inside DuckDB as an extension. Claims: a competent
graph system must first be a competent analytical RDBMS (c1-c8: columnar storage,
vectorized execution, morsel-driven parallelism, a good optimizer, bulk APIs, an
out-of-core buffer manager, explicit memory control), then add fast CSR creation (g1),
bulk path finding (g2), worst-case-optimal joins (g3) and factorization (g4) (§2).

**How it works.** The parser extension rewrites PGQ into plain SQL with joins; path
finding goes through vectorized scalar UDFs: a CSR built on the fly per query from the
edge table (Listing 1: degree count, prefix sum, fill), then multi-source BFS with
512-bit lanes per node (Listing 2, AVX-512). ANY SHORTEST only; no ALL Kleene star, no
path grouping at that time (§1, footnote 4). Generic optimizations added to DuckDB:
shared hash tables for repeated identical joins, "perfect" joins and aggregates on
dense row ids (§3).

**Results, with their conditions.** 48 vCPU, 248 GB, NVMe RAID-0, cold database, 1 h
timeout (§4). Path finding on SNB Person-knows-Person, 16K pairs, SF10-SF3000: Umbra's
recursive SQL runs out of memory; Neo4j (bidirectional) finishes everything; DuckPGQ
(unidirectional MS-BFS) "generally" beats Neo4j (Fig. 3). LSQB SF10-SF100: DuckPGQ and
Umbra within an order of magnitude; Neo4j fails four queries at SF100; Q6 and Q9
(explosive paths) finish only on Umbra with its WCO join, or on nobody (Fig. 2).

**Limits.** The CSR is rebuilt per query (the authors present this as an advantage under
updates; `chakraborty-2025-recursive` § 5.2 found the build dominates end-to-end time).
Unidirectional search. g3 and g4 left as future work. Numbers are in figures only.

**Takeaways for Everygraph.**
- The g1-g4 list is a fair checklist for the m9-03 bridge target. Our store gives g1
  for free (the CSR is the store); a bridge to DuckDB would rebuild it per query unless
  DuckPGQ can mount an external CSR. Where: m9-03. Test: in E-r6-2's DuckDB arm, time
  CSR build separately from the query.
- MS-BFS with 512 lanes needs 3 × 64 B of lane state per node per batch (plus parents
  for paths); with `duckpgq-2026` (39.7 GB on lj for unbounded paths) this is the reason
  to bound lanes by the budget in our own batch API (#49, #91). Cost: none now.

**Safe claims and do-not-claim.** Safe: "DuckPGQ builds a CSR per query and runs
multi-source BFS with 512 lanes (ten Wolde et al. CIDR 2023, §3)". Do not quote its
speed against Neo4j as a number: figures only, cold runs, 2022 versions.

**Citation leads.** Then et al. MS-BFS (VLDB 2015); LSQB (Mhedhbi et al. GRADES-NDA 2021);
Groß, ten Wolde, Boncz CIDR 2025 (carded).

**Decision proposed.** monitor.
