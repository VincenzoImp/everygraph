---
id: dhulipala-2018-gbbs
title: Theoretically Efficient Parallel Graph Algorithms Can Be Fast and Scalable
authors: Laxman Dhulipala, Guy E. Blelloch, Julian Shun
year: 2018
venue: SPAA 2018, pp. 393–404 (extended arXiv version v4, 2019)
doi: 10.1145/3210377.3210414
arxiv: 1805.05208
record: crossref:10.1145/3210377.3210414; arxiv:1805.05208
fulltext: https://arxiv.org/abs/1805.05208 (v4)
local: /home/tux/graphlab/papers/storage/2018-dhulipala-gbbs.pdf sha256:5c3d105f85bf8ce9d1b574455aa7034b7636aa8cfe542610a3fc35e7fe7cb8ea
code: https://github.com/ParAlgo/gbbs @ dbd1dcad582c0a316c5ba0d5524319d596dd82da (2026-10-11, MIT)
read: partial
read_parts: [abstract, §1 (compression paragraph), §6 intro, §6.4 primitives on compressed graphs, §7.1 setup and Table 2, compressed-format sentences in §5 (MSF, matching); code gbbs/macros.h:83, gbbs/encodings/byte_pd_amortized.h:180-215]
retrieved: 2026-11-30
area: r5-storage
cites: [shun-2015-ligraplus, boldi-2004-webgraph]
cited_by: []
---
**Problem and contract.** Work-efficient, low-depth parallel graph algorithms (20 problems) on a
single 72-core machine with 1 TB, up to Hyperlink2012 symmetrized (3.56 G vertices, 225.8 G
edges). Compression is the means to fit the largest graphs; this card covers only that part.

**How it works.** The Ligra+ "parallel-byte" format: lists above a constant split into blocks of
1,000 neighbours (`macros.h:83 PARALLEL_DEGREE = 1000`), each block difference-coded from the
source, with block offsets (§6.4). GBBS adds primitives with O(log n) depth on these lists:
map (parallel over blocks), map-reduce, filter and pack (decode to a scratch array of deg(v) or
2·deg(v), then re-encode blocks in parallel with a prefix sum of sizes), and intersection that
binary-searches block starts and recurses (§6.4). The amortized variant stores per list a
"virtual degree" and per-block start offsets so pack can drop entries without moving blocks
(`byte_pd_amortized.h:194-215`).

**Results, with their conditions.** 72-core 4×Xeon E7-8867 v4, 1 TB, g++ 5.4, `numactl -i all`
(§7.1). LiveJournal, com-Orkut, Twitter, 3D-Torus run uncompressed; ClueWeb, Hyperlink2014,
Hyperlink2012 run compressed (§7.1).
- Hyperlink2012-Sym needs 330 GB compressed, "less than 1.5 bytes per edge" (§1); our
  division: 330e9 × 8 / 225.8e9 ≈ 11.7 bits/edge (web graph, order of the dataset).
- Uncompressed edges alone would exceed 900 GB (§1).
Counted: running times of the algorithms (Tables 3–4, not read in detail). Left out in the
parts read: any compressed against uncompressed time on the same graph.

**Limits.** The authors: none stated for compression. Ours: no A/B of compression cost in
the read sections; the size figure is for a web graph with natural locality and cannot be
compared to social graphs.

**Takeaways for Everygraph.**
- Hub handling (m1-17): GBBS shows which kernel primitives a chunked record must serve:
  parallel map over blocks, filter/pack via scratch decode, and intersection that skips by
  block starts. This sets the API of chunked records for m3-01 (edge map) and m3-08
  (triangles). Cheapest test: the m1-17 A/B already includes triangle forward lists; add one
  intersection kernel that skips by chunk start.
- The pack primitive rewrites compressed lists in place; Everygraph's store is read-only,
  so only map, filter and intersection transfer.
- Codec 0, compact tier: no change.
- Licence MIT; ideas only.

**Safe claims and do-not-claim.** Safe: "GBBS stores Hyperlink2012-Sym (225.8 G edges) in
330 GB with Ligra+ parallel-byte coding (Dhulipala et al. 2018, §1)"; "it implements map,
filter, pack and intersection on 1,000-entry difference-coded blocks with O(log n) depth
(§6.4)". Do not claim: a measured speed cost or gain of compression from this paper.

**Citation leads.** Dhulipala et al. 2016 recursive graph bisection (ref [43]); Aspen (PLDI
2019) and CPAM/PaC-trees (PLDI 2022), local PDFs; the GBBS benchmark paper (TOPC 2021).

**Decision proposed.** monitor; use §6.4 as the primitive list for the m1-17 design note.
