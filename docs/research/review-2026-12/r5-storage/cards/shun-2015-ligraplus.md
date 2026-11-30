---
id: shun-2015-ligraplus
title: "Smaller and Faster: Parallel Processing of Compressed Graphs with Ligra+"
authors: Julian Shun, Laxman Dhulipala, Guy E. Blelloch
year: 2015
venue: 2015 Data Compression Conference (DCC), pp. 403–412
doi: 10.1109/DCC.2015.8
record: crossref:10.1109/DCC.2015.8
fulltext: author copy (CMU), local file
local: /home/tux/graphlab/papers/storage/2015-shun-ligraplus.pdf sha256:380088279207bfbb7d60a25ee2c332938a84799f148f0a6127e44f53c9c526c4
code: https://github.com/jshun/ligra @ 8763202ef09ebf8c5f7d7787cf72f3ca55efbe4c (2024-02-18, MIT)
read: full
read_parts: [§1–5, Fig. 1–7, Tables 1–2; ligra/byte-pd.h:36, 100-140]
retrieved: 2026-11-30
area: r5-storage
cites: [boldi-2004-webgraph]
cited_by: [dhulipala-2018-gbbs, besta-2018-loggraph, chen-2023-compressgraph, xu-2024-laconic, besta-2018-compressionsurvey]
---
**Problem and contract.** Run a broad set of parallel graph algorithms (BFS, BC, radii,
components, PageRank, Bellman–Ford) directly on compressed adjacency, in memory, with the Ligra
interface unchanged. Lossless; shared memory; 40 cores.

**How it works.** Per list: first neighbour as a signed difference from the source, then gaps
(§2). Three codes (§3): byte codes (7 data bits + continue bit), nibble codes (4-bit), and
"byte-RLE": runs of up to 64 gaps with the same byte length (1–4) share one header byte (2 bits
length, 6 bits count), so no continue bits. Offsets and degrees are stored uncompressed.
**Hub chunks:** lists longer than T split into chunks of T edges; each chunk's first edge is
coded relative to the source; the list stores a 4-byte offset per chunk except the first
(`byte-pd.h:108-128`, `PARALLEL_DEGREE 1000` at line 36). Chunks decode in parallel; the dense
edge map's early exit works inside each chunk. Extra space ≤ |E|/T − |V| offsets (§3).

**Results, with their conditions.** 40-core 4×Xeon E7-8870, hyper-threading, 256 GB, Cilk Plus,
icpc 12.1, median of 3 (§4). Best of several reorderings per graph ("locality … already quite
good without reordering").
- Size incl. offsets and degrees (Table 1): com-Orkut 950 MB raw → 440 MB byte (15.0 bits/edge
  by our division), 466 MB byte-RLE, 421 MB nibble; com-LJ 294 → 152 MB byte (17.5 bits/edge);
  uk-union 45.9 → 15.5 GB byte, 10.9 GB nibble. Average 53 % (byte), 56 % (byte-RLE), 49 %
  (nibble) of raw.
- Time (Table 2, Fig. 6): on 40 cores byte-RLE is 14 % faster than Ligra on average, byte 8 %
  faster, nibble 35 % slower; range 2.2× faster to 1.1× slower. On one thread byte-RLE is 3 %
  slower, byte 13 %, nibble 73 %.
- Hub chunks: without them some application/graph pairs were up to 2× slower; T from 100 to
  10,000 performed alike; T = 1,000 chosen (§3, no table).
Counted: algorithm time; encoding time excluded. Left out: random single-list latency,
cold cache, memory budgets, the size of chunk offsets alone.

**Limits.** The authors: offsets and degrees uncompressed. Ours: the chunking claim has no
table; "up to 2× slower" is text only. The chunk early exit changes the order of
`srcTarg` calls; Ligra's algorithms tolerate it, but Everygraph's D14 determinism needs results
independent of that order.

**Takeaways for Everygraph.**
- Codec 0: byte codes after the best reordering land at 15.0 (orkut) and 17.5 (lj)
  bits/edge, the same range as codec 0 in input order (16.64, 17.99). Byte-RLE is the
  closest scalar relative of Stream VByte and was the fastest of the three. No change.
- Hub handling (m1-17): the reference design. Chunk first entry relative to source; one 4-byte
  offset per chunk; T = 1,000; ≈0.032 bits/entry for offsets plus a larger first code per chunk
  (our arithmetic). Chunk boundaries depend only on the degree, so they are data-defined (D14
  safe). Cheapest test: the m1-17 A/B at T ∈ {256, 1,024, 4,096} as already specified; this
  paper adds that T is flat over 100–10,000, so one T suffices for a go/no-go.
- Licence MIT; ideas only.

**Safe claims and do-not-claim.** Safe: "Ligra+ splits lists above T = 1,000 into chunks,
each restarting from the source, with one offset per extra chunk (Shun et al. 2015, §3)";
"on 40 cores byte-RLE is 14 % faster than uncompressed Ligra on average (Fig. 6)". Do not
claim: a measured gain of hub chunking (text only, no table), or that compressed is faster
on one thread.

**Citation leads.** Blandford et al. (SODA 2003, ALENEX 2004); Kourtis et al. CSX (PPoPP 2011);
citers: CPAM/PaC-trees (PLDI 2022, local PDF), CPMA (PPoPP 2024), "Traversing Large Compressed
Graphs on GPUs" (IPDPS 2023), CompressGraph (carded).

**Decision proposed.** adopt the chunk design as the m1-17 candidate; experiment as m1-17 says.
