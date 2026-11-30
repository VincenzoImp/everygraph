---
id: kumar-2016-gstore
title: "G-Store: High-Performance Graph Store for Trillion-Edge Processing"
authors: Pradeep Kumar, H. Howie Huang
year: 2016
venue: SC 2016
doi: 10.1109/SC.2016.70
fulltext: authors' copy (George Washington University)
local: /home/tux/graphlab/papers/r8-scale/2016-kumar-gstore.pdf sha256:721ce9a31ff685c939866df713e49ad69095f9a548a187581892bcc75b39601d
code: not checked
record: Crossref 10.1109/sc.2016.70; Semantic Scholar pending (HTTP 429 on 2026-11-30)
read: full
read_parts: [all 12 pages: §§ I–IX, Tables I–III, Figs. 1–15 (plot values only where the text states them)]
retrieved: 2026-11-30
area: r1-ooc
cites: [zheng-2015-flashgraph, zhu-2015-gridgraph, roy-2013-xstream]
cited_by: []
---
**Problem and contract.** Semi-external BFS, PageRank and WCC on SSD arrays up to a trillion
edges; vertex metadata in memory, edges in 2-D tiles on disk.

**How it works.**
- **Format.** Undirected graphs store only the upper triangle; tiles of 2^16 × 2^16 vertices
  store 2-byte local ids ("smallest number of bits"), 4 bytes per edge (§ IV). Tiles are
  grouped into physical groups sized so that the group's metadata fits the LLC (§ V-A).
- **I/O.** Linux AIO with direct I/O, many tile reads batched in one call; selective reads
  of active tiles only (§ V-B).
- **Memory (slide-cache-rewind, § VI).** "Extra memory dedicated for streaming the graph
  data provides limited benefit" (Fig. 2(c)), so streaming gets the minimum: two 256 MB
  segments, one in I/O and one in compute. The rest is a **cache pool**. A processed
  segment goes into the pool; when the pool is full, rules on algorithm metadata keep only
  tiles that the next iteration needs ("proactive caching"). At the start of the next
  iteration the engine **rewinds**: it processes the pool and the last two segments first,
  with no I/O, then streams the rest.

**Results, with their conditions.** 2 × 14-core Xeon E5-2683, 8 SATA SSDs (Samsung 850 EVO)
in RAID 0, 8 GB for streaming and caching (4 GB for Twitter, Friendster, Subdomain).
- Over X-Stream: 17×/21×/32× (BFS/PageRank/CC) on Kron-28-16; over FlashGraph about 2×
  PageRank and 1.5× CC, 1.4× BFS on undirected graphs, 20% slower BFS on directed Twitter
  (§ VII-B, Fig. 9). FlashGraph's PageRank is a different (delta) algorithm.
- Slide-cache-rewind against two 4 GB segments with the same 8 GB: over 60% for BFS, over
  35% for PageRank and WCC on Kron-28-16 (Fig. 13).
- Cache size 1 → 8 GB on Kron-28-16: over 30% faster; Twitter 1 → 4 GB: up to 46% (BFS),
  39% (PageRank), 37% (WCC) (Fig. 14).
- The space saving gives more than its own factor (4.9× BFS for 4× less data), "because
  G-Store is able to cache more data" (Fig. 10).
- 4 SSDs: close to 4×; 8 SSDs: about 6×, PageRank CPU-bound first (Fig. 15).

**Limits.** Only BFS, PageRank, WCC; SATA SSD array; comparisons mix storage formats (the
symmetry trick halves bytes, which the baselines do not use).

**Takeaways for Everygraph.**
- Direct, independent evidence for synthesis § 2.2 lesson 1 and § 2.4: give the stream the
  minimum memory, give the rest to a **fixed resident set** reused across iterations, and
  process the resident part first. "Rewind" is the alternating scan made explicit. Where:
  E-R2, #46.
- Smaller bytes compound: a compact format both cuts reads and raises the resident
  fraction for the same budget (the same lever as GraphMP's compressed cache).
- The cache-size curve is measured on SATA SSDs, where f* > 0 by our model; it does not
  predict a gain on our NVMe for PageRank (f* = 0, P1).

**Safe claims and do-not-claim.**
- Safe: with 8 GB, minimal streaming segments plus a cache pool with rewind beat two large
  segments by 35–60% on their Kron-28-16 runs.
- Do not claim: G-Store's speed-ups as format-neutral; the baselines read 2–4× more bytes.

**Citation leads.** Graphene (same group); FlashGraph; GridGraph; Kumar and Huang's later
GraphOne (r9) and SafeGraph.

**Decision proposed.** evidence for T5 and E-R2 (fixed resident set, processed first).
