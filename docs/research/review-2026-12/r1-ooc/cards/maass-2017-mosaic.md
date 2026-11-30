---
id: maass-2017-mosaic
title: "Mosaic: Processing a Trillion-Edge Graph on a Single Machine"
authors: Steffen Maass, Changwoo Min, Sanidhya Kashyap, Woonhak Kang, Mohan Kumar, Taesoo Kim
year: 2017
venue: EuroSys 2017
doi: 10.1145/3064176.3064191
fulltext: authors' copy (earlier review, helper)
local: /home/tux/graphlab/sota-2026-11-26/papers/ooc/mosaic-eurosys17.pdf sha256:b813c9c130e96be8e7840481645e71fe4dd805299a4b0219ad7ef4a7c49c8b4a
code: not read
record: S2:4e28693070356f6ec08bd1246e61fd9e7aa5eac0
read: secondary
read_parts: [the earlier review's helper summary (memory-bounded I.7; ooc.md § 1)]
retrieved: 2026-11-30
area: r1-ooc
cites: [zhu-2015-gridgraph, roy-2013-xstream]
cited_by: []
---
**Problem and contract.** A trillion-edge graph on one machine with NVMe SSDs and Xeon Phi
coprocessors.

**How it works (secondary).** Tiles of edges ordered by a Hilbert curve for locality;
compressed tile format; edge processing on the coprocessors, vertex updates on the host.

**Results, with their conditions.** Not re-read.

**Limits.** Special hardware (Xeon Phi); not a determinism design.

**Takeaways for Everygraph.** Hilbert-ordered tiles are a locality order for the 2-D grid of
#114, if it is ever built ("LATER" in the earlier review).

**Safe claims and do-not-claim.** Safe: Mosaic processes a trillion-edge graph on one machine
with Hilbert-ordered tiles. Do not claim timings.

**Citation leads.** MOSAIC-flash / later Hilbert-tile works; GraphChi.

**Decision proposed.** defer to #114.
