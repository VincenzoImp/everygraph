---
id: apostolico-2009-bfscompression
title: Graph Compression by BFS
authors: Alberto Apostolico, Guido Drovandi
year: 2009
venue: Algorithms 2(3), pp. 1031–1044
doi: 10.3390/a2031031
record: crossref:10.3390/a2031031
fulltext: https://www.mdpi.com/1999-4893/2/3/1031/pdf (open access, CC BY 3.0)
local: /home/tux/graphlab/papers/r5-storage/2009-apostolico-bfs.pdf sha256:6e4641ca7a1ba5246fcc65050b5f8bbfcd513b96340c2e940279f263dc9c0c3f
code: none read (C implementation mentioned in §5)
read: full
read_parts: [§1–6, Tables 1–10, Fig. 1–5]
retrieved: 2026-11-30
area: r5-storage
cites: [boldi-2004-webgraph]
cited_by: [versari-2021-zuckerli]
---
**Problem and contract.** Compress web-like graphs without URL order, with fast retrieval of one
adjacency list and a fast edge test. Lossless; vertex ids are relabeled.

**How it works.** Phase 1: a BFS assigns consecutive ids to each node's unvisited neighbours and
stores only their count k_i (the "traversal list"); the BFS-tree edges (≈|V|−1) become implicit
(§3). Phase 2: nodes are coded in chunks of l ("compression level"). Each entry is a gap
against the previous entry in the list (α, φ types) or against the same position in the
previous list (β, χ types); runs of identical rows, degree gaps, runs of equal entries and
"boxes" of identical rows are run-length coded; types and flags by Huffman, numbers by a new
π_k code (§3–4). An edge test uses the BFS-tree range to answer without decoding when j ≥ a
(Fig. 4).

**Results, with their conditions.** LAW web graphs (cnr-2000 … arabic-2005); Core 2 Duo T7300
2 GHz, 2 GB; C (gcc 4.3) vs BV in Java 1.6, GC off (§5).
- Size (Table 8), bits/link, offsets not counted: l = 10^4: 1.00–2.71; l = 8: 1.57–3.48;
  l = 4: 2.09–4.20. BV R=3: 2.03–4.83; BV R=∞: 1.46–4.05.
- Random list (Table 9): l = 8 1.40–3.16 µs, l = 4 0.95–2.11 µs; BV R=3 1.66–2.80 µs.
- Edge test (Table 10): 0.59–1.81 µs, < 60 % of list time.
Counted: data bits only; offsets stored at 64 bits/node in the code but excluded from sizes.
Left out: social graphs, parallel decode, memory of the BFS at build time.

**Limits.** The authors: offset cost argued theoretically only. Ours: the method needs its own
BFS relabeling, so it cannot run on input order; on a 2009 laptop the timings are not
comparable to today; random access needs decoding up to l lists. Zuckerli later found it
worse than BV on hw-2009, tw-2010 and uk-2007 and crashing on eu-2015 (versari-2021-zuckerli,
Table 7).

**Takeaways for Everygraph.**
- Codec 0, hub handling: none.
- Compact tier: a chunked context coder with "gap against the previous row's same position"
  is an idea for ordered graphs; Zuckerli dominates it on size. Not a census candidate.
- Orders: BFS order is a cheap locality order; m1-09 already covers stronger ones.

**Safe claims and do-not-claim.** Safe: "BFS-order compression reached 1.0–2.7 bits/link on
LAW web graphs at l = 10^4, excluding offsets (Apostolico–Drovandi 2009, Table 8)". Do not
claim: results on social graphs or a size including offsets.

**Citation leads.** Chierichetti et al. KDD 2009 (social network compression); Asano et al.
COCOON 2008; Buehrer–Chellapilla WSDM 2008; Claude–Navarro Re-Pair (already queued by E).

**Decision proposed.** reject (superseded by Zuckerli and BV on size; needs its own relabeling).
