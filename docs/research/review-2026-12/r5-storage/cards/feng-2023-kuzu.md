---
id: feng-2023-kuzu
title: KÙZU Graph Database Management System
authors: Xiyang Feng, Guodong Jin, Ziyi Chen, Chang Liu, Semih Salihoğlu
year: 2023
venue: CIDR 2023
doi: none (CIDR proceedings have no DOI)
record: none — Semantic Scholar returned 429 on three tries; Crossref has no CIDR record. Bibliographic data from the paper's title page (CC BY 4.0)
fulltext: https://www.cidrdb.org/cidr2023/papers/p48-jin.pdf (CIDR open proceedings)
local: /home/tux/graphlab/papers/ingest-query/2023-jin-kuzu.pdf sha256:01dc584f203c4a183431beab17d956ee5fcefabd2b834f0b90e505a4d0c1a1b6
code: https://github.com/LadybugDB/ladybug @ ea5848c65e85c5fc5c746154dafdfec2945fc266 (MIT; Kùzu fork, clone at /home/tux/graphlab/scratch/competitors/ladybug)
read: full (paper); code partial
read_parts: [§1–6, Tables 1–3, Figs. 1–6; code: CMakeLists.txt:181-185, cmake/templates/system_config.h.in:46-58, src/include/common/constants.h:80-81, src/include/storage/table/csr_node_group.h:85-135, src/include/storage/compression/compression.h:115-121]
retrieved: 2026-11-30
area: r5-storage
cites: []
cited_by: []
---
**Problem and contract.** An embeddable, disk-based, transactional but read-optimized
graph DBMS (property graph model, openCypher). The paper is mostly about the query
processor (factorized vectors, ASP-Join, multiway WCO join); storage gets one paragraph
(§2).

**How it works.** Storage (§2, p. 2): structured node properties in "vanilla column files";
edges double-indexed (forward and backward) in CSR adjacency indices holding neighbour ids
(and labels unless DDL fixes them); edge properties in separate CSR structures "parallel"
to the adjacency, also double-indexed, "this has storage and update costs" but gives
sequential scans of a node's edges and their properties in both directions. Hash primary-key
index per node table. Buffer manager with fixed 4 KB pages and GClock. WAL; one writer,
many readers, serializable (§2, p. 3). The paper does **not** describe node groups or
compression. The code of the Ladybug fork (not the 2023 system) shows: node groups of
2^17 rows (`CMakeLists.txt:181`); CSR regions of 2^10 lists with a packed-CSR gap density of
0.8 to 1.0 (`constants.h:80-81`, `csr_node_group.h:102-112`), i.e. PMA-style gaps for
in-place inserts; a scan pins one persistent chunked group plus a list of in-memory groups
(`csr_node_group.h:120-134`), i.e. a per-node-group base plus in-memory delta merged at
checkpoint; column compression kinds: uncompressed, integer bitpacking, boolean bitpacking,
constant, ALP floats (`compression.h:115-121`). No gap/delta coding of neighbour ids appears
in that list.

**Results, with their conditions.** 2 × E5-2670 (16 cores), 256 GB, 8 threads, 64 GB buffer
pool, best of 3 (§4). LDBC-SNB SF100 short reads: Kùzu wins 2–4-hop reads, DuckDB 0.4 wins
1-hop (Table 1). Selectivity sweeps (Table 2) and cyclic queries on web-BerkStan and LJ
(Table 3). **No storage size, load time or update measurement.** Not relevant to analytics
kernels.

**Limits.** Authors: vision paper; outer joins not optimized; cardinality estimates are
magic constants (§3.6). Ours: the storage claims are design statements without numbers.

**Takeaways for Everygraph.**
- (b) Supports Everygraph's split: hot edge properties stored in CSR order next to the
  adjacency, so a list scan reads its properties sequentially (§2). Kùzu pays a second
  copy for the backward direction; Everygraph's `.in` side would pay the same.
- (b) Lightweight column encodings in the fork (bitpacking, constant, ALP;
  `compression.h:115-121`) are per-chunk choices, not Arrow buffers. Evidence that a
  graph store chose lightweight codecs over plain buffers for properties; it gives no
  numbers.
- (c) Kùzu's answer to updates is gapped CSR per node group plus in-memory deltas merged at
  checkpoint (code). Same shape as base + segments, but mutable in place; gaps cost space.
- (a) 4 KB pages with WAL and a single-writer commit — a database file, not a
  hash-checked, append-only container. Determinism of bytes: says nothing.

**Safe claims and do-not-claim.** Safe: "Kùzu stores edge properties in CSR structures
parallel to the adjacency, in both directions (CIDR 2023, §2)." Do not cite the CIDR paper
for node groups or compression; cite the code at a commit, and say it is the Ladybug fork.

**Citation leads.** Gupta, Mhedhbi, Salihoglu, "Columnar Storage and List-based Processing
for GDBMSs" (PVLDB 14, 2021, doi 10.14778/3476249.3476297) — the storage design Kùzu
implements; A+ Indexes (ICDE 2021); Kùzu SIGMOD Record 2023 (doi 10.1145/3631504.3631514).

**Decision proposed.** monitor; queue Gupta et al. 2021 for property-column layout (b).
