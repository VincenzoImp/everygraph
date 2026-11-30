---
id: fuchs-2022-sortledton
title: "Sortledton: a Universal, Transactional Graph Data Structure"
authors: Per Fuchs, Domagoj Margan, Jana Giceva
year: 2022
venue: PVLDB 15(6):1173-1186
doi: 10.14778/3514061.3514065
record: crossref:10.14778/3514061.3514065
fulltext: https://www.vldb.org/pvldb/vol15/p1173-fuchs.pdf
local: /home/tux/graphlab/papers/dynamic/2022-fuchs-sortledton.pdf sha256:b4cf3b014be787cbee34ce34de99c20fcf902ca2e95869df51d2e375766f755d
code: https://github.com/PerFuchs/gfe_driver (not cloned)
read: full
read_parts: [pp. 1173-1184: §§1-9, Tables 1-2, Figs. 4, 6-14 (text and captions)]
retrieved: 2026-11-30
area: r5-storage
cites: []
cited_by: [su-2025-revisiting, yu-2024-lsmgraph]
---
**Problem and contract.** An in-memory graph store that takes single-edge transactional
updates (MVCC, serializable) while analytics, traversals and triangle counting run on
consistent snapshots (§§1-3). Durability is out of scope: "we propose using group
commits, command write-ahead logging, and snapshotting ... However, we do not implement
it" (p. 1179); disk logging is off for all systems in the evaluation (§7, p. 1180).

**How it works.** Adjacency-list design: a two-level concurrent vector maps dense vertex
ids to records (Fig. 5). Each neighbourhood is a sorted set: a power-of-two sorted vector
below the block size, an unrolled skip list of sorted blocks (fill 50-100%) above it
(§4.2, Fig. 6). Block size 512 in the evaluation (§7). Edge properties sit at the end of
each block, in edge order ("columnar", §4.2). Versions are a linked list behind the edge
only when an edge has more than one version (§5). A sparse-to-dense id translation
(hash map plus vector) costs 2|V| (§7.3). The analysis in §3 drives the design: blocks of
>= 256 edges scan as fast as one contiguous vector (Fig. 4b); a dense id domain matters
more (up to 6x, Fig. 4c) than sequential vertex order.

**Results, with their conditions.** Dual Xeon E5-2680v4, 256 GB, gcc 10.2, median of 5
(§7). Graphs: Graphalytics set, stored as undirected with 8 B per vertex and 16 B per
weighted edge (Table 1). Up to 4.8 M checked inserts/s at 56 threads on graph500-24
(Fig. 12). Kernels within 1.22x of CSR on average (abstract; Fig. 13). Memory on
graph500-24 in the insert/delete mix (Fig. 11c, §7.3): Sortledton 18 GB, Stinger 27 GB,
Teseo 48 GB, against 8.3 GB for a static CSR, so 2.1x; the authors attribute it to 75% block
fill and the 2|V| translation. Left out: the CSR baseline is uncompressed with 16-byte
weighted edges; no compressed store; no persistence cost; the "1.2x of CSR" is an average
over kernels and graphs where some cells are missing (Fig. 13).

**Limits.** Authors: per-vertex locks hurt bursty, creation-ordered loads (Fig. 10,
§7.2); delete_vertex is O(D). Ours: no file format at all; the store is pointer-linked
blocks. Its memory (about 2x a 16 B/edge CSR) is far above the `.eg` base (2-3 B/entry).

**Takeaways for Everygraph.**
(a) Container: says nothing. (b) Property columns: one small point that agrees with ADR
0009/0028: hot edge properties stored in the same order as the adjacency, apart from it
(§4.2). (c) Base plus segments: Sortledton argues against read- and write-optimized
segments ("lower read performance or reduced freshness", unstable throughput, §8 and
Fig. 11b). That critique targets freshness at single-edge granularity, which Everygraph
does not promise; m9-04 appends batches and commits. Two measured points do transfer:
blocks of >= 256 neighbours lose nothing on scans (Fig. 4b), so segment merges need not
produce one contiguous list per node to keep scan speed; and a dense id domain is worth
more than vertex order (Fig. 4c), which supports ADR 0028's layered dictionary that keeps
every id dense on growth. Cheapest test: the m9-04 run-count experiment.

**Safe claims and do-not-claim.** Safe: "an in-memory transactional sorted-set store used
about 2.1x the memory of an uncompressed weighted CSR on graph500-24 and ran Graphalytics
kernels within 1.2x of it on average (Fuchs et al. 2022, Fig. 11c, Fig. 13)". Do not claim it
persists, or that its 2.1x holds against a compressed base. Do not cite the 1.2x for
billion-edge graphs beyond those in Fig. 13.

**Citation leads.** Teseo (PVLDB 2021); LLAMA (ICDE 2015) for multi-snapshot CSR runs;
GraphOne (FAST 2019); unrolled skip list of Platz et al.; Gupta et al. on columnar edge
properties (ref. [24] there, "Columnar storage and list-based processing for graph DBMSs",
Kuzu line of work).

**Decision proposed.** monitor. No format consequence; the block-size and dense-id
measurements are inputs for m9-04.
