---
id: liu-2017-graphene
title: "Graphene: Fine-Grained IO Management for Graph Computing"
authors: Hang Liu, H. Howie Huang
year: 2017
venue: FAST 2017
doi: none (USENIX)
fulltext: https://www.usenix.org/conference/fast17/technical-sessions/presentation/liu
local: /home/tux/graphlab/sota-2026-11-26/papers/ooc/graphene-fast17.pdf sha256:3d8b9d5b0140be94ab65e69f8e397481040a260333c2f3265e92563925a94e0b
code: none read
record: S2:1cefc16d33c2edae687ebe38aef12fd2770ee8c2
read: full
read_parts: [all 17 pages: §§ 1–9, Tables 1–3, Figs. 1–21 (plot values only where the text states them)]
retrieved: 2026-11-30 (full read 2026-11-30, checkpoint 3)
area: r1-ooc
cites: [zheng-2015-flashgraph, zhu-2015-gridgraph, roy-2013-xstream]
cited_by: [lee-2019-basc, kumar-2016-gstore, wang-2026-chunkgraph]
---
**Problem and contract.** Semi-external graph computing on an SSD array: metadata (vertex
state) in DRAM, CSR edges on SSDs, I/O requests at fine grain from the active set.

**How it works.** An IoIterator API hides I/O (§ 2). 512-byte blocks and one bitmap per SSD
(one bit per block): marking the bitmap sorts, deduplicates and merges all requests of an
iteration; merge gap up to 16 blocks, request size capped at 16 KiB because larger AIO
submissions start to block (§§ 3.1–3.3, Figs. 6–7). Kernel AIO (`libaio`) with direct I/O
"to avoid the OS-level page cache" and its "double copy" (§ 3.3, § 5). **One dedicated I/O
thread and one compute thread per SSD**, compute threads steal work (§ 4.2). Row-column
balanced 2-D partitions with equal edges (§ 4.1). Huge pages: preallocated 2 MB pages shared
by many I/O buffers, 1 GB pages for O(|V|) metadata (§ 5).

**Results, with their conditions.** 2 × 6-core Xeon E5-2620, 128 GB, 16 Samsung 850 SATA SSDs,
8-byte vertex ids. Over FlashGraph, GridGraph, X-Stream: 4.3×, 7.8×, 20×; against in-memory
Galois 90% of its speed, Ligra 1.1×, slower than both on BFS (§ 7.1). Dedicated I/O and
compute threads: **+54% on average**, about 2× for PageRank and SpMV (Fig. 14(c)). Bitmap
over a list-based merge: +27% (Fig. 14(a)); on HDD +1%, on NVMe and ramdisk about +70%
(Fig. 18). Huge pages +12%; TLB misses −177× (Fig. 12). 1 → 8 SSDs: 3.3×; 8 → 16 little,
because the CPU becomes the bound (§ 7.5). 512-byte blocks: 20% better I/O utility, "minimal
benefit" for PageRank and SpMV, which load the whole graph (Fig. 20).

**Limits.** SATA SSD array; raw 8-byte lists; its PageRank is delta-push.

**Takeaways for Everygraph.**
- Direct I/O to skip the page cache's double copy: direct support for H1 (synthesis § 1.3),
  now confirmed by P1.
- **Overlap measured:** splitting I/O and compute per device gave +54% on average, about 2×
  for PageRank. The same lever as H2; it sizes what P2 (threads above cores) or a read-ahead
  could give, on their machine. Where: #46, P2.
- Fine-grained blocks and bitmap merging help frontier kernels, not whole scans: our 16 KiB
  merge gap (PR #254) matches their best gap.

**Safe claims and do-not-claim.**
- Safe: Graphene uses direct I/O with kernel AIO; one I/O thread plus one compute thread per
  SSD gave 54% on average over one thread doing both, on their SATA SSD array.
- Do not claim: that the 54% transfers to one NVMe drive; that 512-byte blocks help PageRank.

**Citation leads.** FlashGraph; G-Store (same group); Basc (built on Graphene); Blaze.

**Decision proposed.** adopted (direct reads, T2); evidence for P2 and read-ahead.
