---
id: chen-2002-iopagerank
title: "I/O-efficient techniques for computing PageRank"
authors: Yen-Yu Chen, Qingqing Gan, Torsten Suel
year: 2002
venue: CIKM 2002, pp. 549–557
doi: 10.1145/584792.584882
record: crossref:10.1145/584792.584882
fulltext: https://research.engineering.nyu.edu/~suel/papers/pagerank.pdf (author copy)
local: /home/tux/graphlab/papers/r8-scale/2002-chen-iopagerank.pdf sha256:ec6ce2a3506fffb45fb8c165ee8c7829d17549c3f2492b8ed17596faf1418920
code: none
read: full
read_parts: [§1–7, Figs. 1–6, Tables 6.1–6.2, cost formulas of §5.1–5.4]
retrieved: 2026-11-30
area: r8-scale
cites: [haveliwala-1999-pagerank, chiang-1995-emgraph]
cited_by: []
---
**Problem and contract.** PageRank when the rank vector does not fit in RAM: the fully
external regime. f32 ranks, a fixed number of power iterations, single disk, one thread.
The paper compares four schemes by bytes moved per iteration and by time.

**How it works.** Notation: |V| = bytes of one rank vector, |L| = bytes of the link file,
M = memory, d = number of blocks.
- *Naive* (semi-external): destination vector in RAM, scan source vector and links.
  Cost per iteration `2|V| + |L|` (§5.1).
- *Haveliwala's algorithm* (block nested loop): the destination vector is cut into
  d = |V|/M blocks. The links are pre-split into d files `L_i` (links into block i, sorted
  by source). For each block, scan the whole source vector and `L_i`. Cost
  `(d+1)|V| + (1+ε)|L|`, ε ≈ 0.1 for moderate d (§5.2). **This is the 2-D scheme of the
  m9-07 design note.** The source vector is read d times, so the cost grows with
  |V|²/M.
- *Sort-Merge* (Chiang et al. time-forward routing): each link emits an 8-byte packet
  (destination, value); packets are sorted by destination, combined, merged. Cost
  `2|V| + |L| + 2|P|` (§5.3). Packets are combined in RAM before they are written.
- *Split-Accumulate*: the source vector is cut into d blocks that fit in RAM. `L_i` holds
  the links out of block i, sorted by destination; one record per (destination, group of
  sources in block i). Phase i reads packet file `P_i`, adds it into block i, divides by
  out-degree, then reads `L_i` and writes one combined packet per destination into the
  output bucket of that destination's block (§5.4). Cost `≈ (1+ε')|L| + 2|P|`.
  Combining is free: packets from one `L_i` are written in destination order.

**Results, with their conditions.** Sun Blade 100, 500 MHz UltraSparc IIe, one 7200 rpm
disk, C++, all I/O ≥ 512 KB (§6.1). Real graph: 44.8 M nodes, 652.9 M links (a pruned
2001 crawl); scaled copies of 2× and 4×. Memory 32 MB to 1 GB.
- Table 6.2 (MB): |V| = 180, |L| = 2,878. Haveliwala's `L_i` total 2,966–3,241 and
  Split-Accumulate's `L_i` 2,816–2,902 for d = 1–6. Split-Accumulate's packet files
  `P_i` total 340–423, that is **|P| ≈ 1.9–2.4 |V| and 12–15% of its link files**, because
  combining works on a crawl with link locality. Sort-Merge's packets: 433–510.
- Fig. 4: Naive is best when the vector fits. Split-Accumulate beats Haveliwala's when
  memory is much smaller than the data, and is comparable otherwise. Sort-Merge is the
  slowest: its internal sort of uncombined packets is the bottleneck (16 MB/s radix sort).
- Fig. 5: at 256 MB, the advantage of Split-Accumulate grows with the data size (2× and
  4× scaled graphs).
- §7 (authors): "techniques designed for massive amounts of data are not always a good
  choice for the more common case where the data size is only slightly larger than
  memory".

**Limits.** 2002 hardware (disk, one core); a single crawl and synthetic copies of it;
times read from figures; no thread scaling; f32 only; no determinism discussion. The
scaled graphs keep locality by construction, which favours combining.

**Takeaways for Everygraph.**
1. *The m9-07 design note picks Haveliwala's scheme and compares it with an uncombined
   spill.* The fair alternative is Split-Accumulate with combining. Per iteration the 2-D
   scheme re-reads `d·n·w` bytes of state (w = state bytes per node); Split-Accumulate
   writes and reads `2·|P|` with |P| ≤ min(m, d·n) packets. On a crawl with locality |P|
   was about 2|V|. Where: the m9-07 design note (rewrite the comparison). Cost: none now.
   Test: count, on Friendster and on a web graph (uk-2007 or the WDC host graph), the
   number of distinct (source block, destination) pairs for d = 2, 4, 8, 16. That is a
   one-pass count over the in-lists, minutes of one core.
2. *Split-Accumulate can be deterministic.* Within an iteration, packets for a destination
   arrive in ascending source-block order, and inside a block in ascending source order.
   So the order of terms equals the in-RAM pull order. Bit-identity with our 4-lane pull
   needs each packet to carry the 4 lane partials of its range of list positions (4× the
   value bytes). The 2-D scheme needs the same 4 lane accumulators per destination in
   RAM, which makes its d four times larger. Neither cost is in the design note.
3. *The regime is rarely needed.* The authors' own conclusion matches ours: with large
   RAM, the semi-external form wins.

**Safe claims and do-not-claim.** Safe: "on a 2001 crawl, combined update packets were
about 2× the rank vector and 12–15% of the link files (Chen et al. 2002, Table 6.2)";
"block nested-loop PageRank re-reads the source vector once per destination block".
Do not claim: any time ratio for modern NVMe or many cores; that Split-Accumulate always
wins (it did not when memory was close to the data size).

**Citation leads.** Haveliwala 1999 (Stanford TR 1999-31); Chiang et al. SODA 1995;
the authors' TR-CIS-2002-03; citers on out-of-core PageRank (e.g. GraFBoost 2018 uses the
same sort-reduce idea in hardware).

**Decision proposed.** adopt (as the cost model of the fully external regime in the m9-07
design note); the regime itself stays deferred.
