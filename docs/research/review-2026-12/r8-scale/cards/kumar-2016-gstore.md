---
id: kumar-2016-gstore
title: "G-Store: High-performance graph store for trillion-edge processing"
authors: Pradeep Kumar, H. Howie Huang
year: 2016
venue: SC 2016, pp. 830–841
doi: 10.1109/SC.2016.70
record: crossref:10.1109/sc.2016.70
fulltext: http://www2.seas.gwu.edu/~howie/publications/GStore-SC16.pdf (author copy; the https form has a broken certificate)
local: /home/tux/graphlab/papers/r8-scale/2016-kumar-gstore.pdf sha256:721ce9a31ff685c939866df713e49ad69095f9a548a187581892bcc75b39601d
code: https://github.com/the-data-lab/gstore (not cloned)
read: full
read_parts: [abstract, §I–IX, Tables I–III, Figs. 1–15, Alg. 1–2; full read 2026-11-30 (continuation round)]
retrieved: 2026-11-30
area: r8-scale
cites: []
cited_by: []
---
**Problem and contract.** Semi-external graph processing (vertex state in RAM, edges on an
SSD array) of graphs up to 2^33 vertices and 2^40 edges on one machine. BFS, PageRank,
WCC.

**How it works.**
- 2-D tiles of 2^16 × 2^16 vertices. Inside tile[i, j] an edge is two 16-bit local ids
  (4 bytes), whatever the global id width ("smallest number of bits", §III-B). A
  start-edge array gives each tile's first edge. Undirected graphs store half the matrix.
- The algorithm's per-vertex metadata is indexed per tile with the compact ids, after one
  offset computation per tile.
- Slide-cache-rewind: a fixed streaming memory (8 GB, 256 MB segments) pipelines I/O and
  compute, and keeps tiles needed in the next iteration (§VI).
- 8 SATA SSDs (Samsung 850 EVO) in Linux software RAID-0, 64 KB stripe.

**Results, with their conditions.** 2 × 14-core Xeon E5-2683 (56 threads), 8 SSDs RAID-0,
CentOS 7.1 (§VII).
- Table III (s): Kron-31-256 (2^31 vertices, 2^40 edges): BFS 2,548.5, PageRank (one
  iteration, per the text) 4,214.5, WCC 1,925.1; Kron-33-16 (8.6 B vertices, 2^37
  edges): BFS 1,509.1, PageRank 1,882.9, WCC 849.0. The text says "14 minutes" per
  PageRank iteration on Kron-31-256, which does not match 4,214.5 s; Table III probably
  holds several iterations. Not resolved.
- Memory on Kron-31-256, including 8 GB of streaming buffer: 14 GB BFS, 36 GB PageRank,
  20 GB WCC (§VII-A).
- Kron-33-16 needs 8-byte ids in other systems; G-Store "needs no extra tuning" because
  the tiles hold 16-bit local ids.
- Fig. 15: near 4× on 4 SSDs and about 6× on 8 SSDs (Kron-30-16); PageRank becomes
  CPU-bound before the 8 SSDs saturate.

- *The tile index is the hidden cost of local ids.* Kron-33 needs 512 GB of graph data
  plus a 65 GB start-edge file (§III-C): one entry per tile of the upper half, about
  2^33 tiles at 2^16-vertex partitions. The index grows as (n / 2^16)²; on Twitter 40%
  of tiles are empty and 82% hold fewer than 1,000 edges (§III-B, Fig. 5).
- Symmetry plus 16-bit ids gave 4.9× (BFS) and 4.8× (PageRank) on Kron-28-16 against the
  plain 2-D edge list, more than the 4× byte saving, because more tiles stay cached
  (Fig. 10). Tiles grouped 256 × 256 so that one group's metadata fits the LLC were 57%
  faster in RAM than 32 × 32 groups on Kron-30-16 (Fig. 11).
- Slide-cache-rewind: 7.5 GB of cache with two 256 MB segments, against two 4 GB
  segments: over 60% faster BFS and over 35% faster PageRank and WCC on Kron-28-16
  (Fig. 13). Cache from 1 to 8 GB: up to 30% (Kron-28-16), up to 46% (Twitter BFS)
  (Fig. 14). Directed graphs store out-edges only; on directed Twitter BFS G-Store is 20%
  slower than FlashGraph (Fig. 9).

**Limits.** Kronecker graphs only for the trillion-edge results; tiles of 2^16 make most
tiles tiny or empty on real graphs (Twitter: 40% of tiles empty, §III-B). The format is
not compressed beyond the 16-bit trick. Semi-external, so it does not cover the regime
where state exceeds RAM.

**Takeaways for Everygraph.**
1. *Ids above 2^32 need not widen the stored edges.* Local ids relative to a partition
   base keep entries at their small width; only per-node state indexes need 64 bits.
   Our gap codec is already width-agnostic on disk (ADR 0003). The open question is the
   in-RAM decoded list: kernels receive `&[u32]`. A partition-local u32 list plus a u64
   base keeps kernels at u32 speed. Where: m9-07 ("hybrid u32 local ids within
   partitions"). Test: decode a list into u32 local ids plus a base, against u64 ids, in
   the PageRank pull on a synthetic graph (in-RAM A/B, minutes).
1b. *Local ids need a sparse cell index.* With fixed-width tiles, the cell index grows
   quadratically in n (65 GB at 2^33 vertices). Our option 2 for ids above 2^32 (synthesis
   § 4) must use node ranges of about 2^32, or a doubly compressed cell index (DCSR, as in
   `yu-2021-dfograph`), not G-Store's 2^16 tiles.
1c. *Cache what the next iteration needs, sized to the budget.* Slide-cache-rewind keeps
   the streaming buffer small and gives the rest of the budget to a cache of whole tiles,
   chosen from the algorithm's frontier, and processes the cached tiles first in the next
   iteration. This is a smooth use of the budget (owner's concern 1): every extra byte
   caches more tiles, with no step. It is r1-ooc's question for the block cache.
2. *Several drives scale nearly linearly with RAID-0 for streaming* (Fig. 15) until the
   CPU limits. For m9-13 the drive count is a parameter of the cost model, not a
   design change.

**Safe claims and do-not-claim.** Safe: "G-Store ran BFS, PageRank and WCC on an 8.6 B-vertex
Kronecker graph with 16-bit in-tile ids on one 28-core machine with 8 SATA SSDs (Kumar and
Huang 2016, Table III)". Do not claim its per-iteration time (the text and table
disagree), or that its format suits real web graphs.

**Citation leads.** Ching et al. (Facebook Giraph trillion edges, VLDB 2015); FlashGraph,
X-Stream, GridGraph (r1-ooc); Mosaic (r1-ooc) for trillion-edge single machine; the
group's later Graphene and Graphyti.

**Decision proposed.** adopt (the local-id principle for m9-07); monitor the rest.
