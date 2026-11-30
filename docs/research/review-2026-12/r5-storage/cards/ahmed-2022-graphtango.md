---
id: ahmed-2022-graphtango
title: "GraphTango: A Hybrid Representation Format for Efficient Streaming Graph Updates and Analysis"
authors: Alif Ahmed, Farzana Ahmed Siddique, Kevin Skadron
year: 2022 (arXiv v1); journal version 2024
venue: arXiv cs.DS (v1, 2022-12-22); International Journal of Parallel Programming 52(3):147-170, 2024
doi: 10.1007/s10766-024-00768-x
arxiv: 2212.11935
record: crossref:10.1007/s10766-024-00768-x (also s2:d6efc905ae22595515ddb070b96424ba21c33e49)
fulltext: https://arxiv.org/abs/2212.11935v1
local: /home/tux/graphlab/papers/r9-dynamic/2022-islam-graphtango.pdf sha256:7c3e12371788bcfd584bdeb47d90976f5d4ed8a9b61ee594c9b725e5b39d66ae (file name says "islam"; the first author is Ahmed)
code: none read (paper says "will be made available on GitHub", p. 2)
read: full
read_parts: [arXiv v1 pp. 1-10: §§I-VII, Figs. 1-8, Tables I-IV]
retrieved: 2026-11-30
area: r5-storage
cites: []
cited_by: []
---
**Problem and contract.** An in-memory, mutable graph store for "streaming" graphs: batches
of edge inserts and deletes (1 M edges each) alternate with analytics (BFS, PR, SSSP, CC) in
SAGA-Bench (§VI-A). Inserts check for duplicates first (footnote 1, p. 1). There is no
persistence, no file format, no compression, and no concurrent read during an update batch.
Vertex ids and edge properties are 64-bit (§VI-A B).

**How it works.** One cache-line-sized `edgeMeta` record per vertex (Fig. 2). Three vertex
types by degree: Type1 (deg <= TH0 = 7 unweighted, 3 weighted) stores the edges inside the
record; Type2 (TH0 < deg <= TH1 = 32) is a growable array with linear search; Type3
(deg > TH1) keeps the array plus an open-addressing hash table (load <= 0.5) that maps dst to
the array slot (§III, Fig. 2). Deletion swaps the last edge into the hole, so each list stays
dense and unsorted (§IV-B). The hash table probes inside one cache line before it moves to
another line (Fig. 3, §V-A). A per-thread power-of-two free-list pool backs all arrays
(§V-B, Fig. 4). Vertices are partitioned to fixed threads ("chunked", §V-C).

**Results, with their conditions.** Ryzen 3900X, 12 cores, 32 GB, SMT and turbo off;
graphs Orkut, LiveJournal, Wiki-topcats, Wiki-talk (5 M to 117 M edges, Table II), edges
shuffled, batches of 1 M, geometric mean of per-batch throughput (§VI-A). Against four
SAGA-Bench formats (all adjacency lists or hash tables, none compressed, none CSR):
4.5x insert, 3.2x delete, 1.1x analytics throughput on average (abstract, Figs. 5-6).
Memory per edge (Table III, p. 8): GraphTango 33.6-34.6 B/edge on the three larger graphs
and 116.9 B/edge on Wiki-talk; a plain shared adjacency list needs 8.8-23.3 B/edge.
So the hybrid costs 3.9x the memory of the simplest list on average (§VI-C). Left out: no
static CSR baseline, no compressed baseline, graphs of at most 117 M edges, no
persistence or crash cost, no point-query latency.

**Limits.** Authors: load imbalance of fixed vertex partitions (§V-C); Type1 slots waste
memory on very sparse graphs (Wiki-talk). Ours: the store is a heap of pointers; nothing
in it maps to an immutable, positional-read file. The memory cost (>= 33 B/edge with 8-byte
ids) is 15x or more above the `.eg` base (about 2-3 B/entry, 16-23 bits with index).

**Takeaways for Everygraph.**
(a) Single-file container, aligned sections, hashes, A/B commit, deterministic bytes: says
nothing. (b) Property columns: says nothing beyond a `[prop]` slot next to `dst` in each
edge (Fig. 2), a row layout. (c) Static compressed base plus segments: says nothing about
runs or compaction; it is a pure in-place mutable structure. The one transferable idea is
for an in-memory write buffer (the "memtable" of a future m9-04 segment writer): degree-
adaptive containers, with small lists inline in a fixed per-vertex record and hash
indexes only for hubs. LSMGraph's MemGraph (yu-2024-lsmgraph) makes the same split.
Where: m9-04, the buffer that becomes a segment on flush. Cost: a dedup hash per hub; the
buffer is transient and its iteration order must not leak into results (unsorted lists;
D14). Cheapest test: none needed now; m9-04 is not started.

**Safe claims and do-not-claim.** Safe: "a degree-adaptive in-memory format (inline,
array, array plus hash) beat four SAGA-Bench formats on update throughput at 3.9x the
memory of a plain adjacency list (Table III)". Do not claim: anything about CSR, compressed
graphs, disk or file formats, or graphs above 117 M edges. Do not cite the 1.1x analytics
gain as a gain over static stores; no static store was measured.

**Citation leads.** SAGA-Bench (Basak et al., ISPASS 2020) for the definition of short- and
heavy-tailed batches; DZiG (EuroSys 2021) and RisGraph (SIGMOD 2021) integrations
(Fig. 8); GraphTinker (IPDPS 2019); the IJPP 2024 version (not read; may differ from v1).

**Decision proposed.** reject for the format (in-memory only, no file, high memory per
edge); monitor its degree-adaptive split as one input to the m9-04 write buffer design.
