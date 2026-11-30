---
id: besta-2018-compressionsurvey
title: Survey and Taxonomy of Lossless Graph Compression and Space-Efficient Graph Representations
authors: Maciej Besta, Torsten Hoefler
year: 2018
venue: arXiv preprint (v2, 27 Apr 2019; 54 pages)
arxiv: 1806.01799
record: openalex:W2805674303; arxiv:1806.01799 (no published version found)
fulltext: https://arxiv.org/abs/1806.01799
local: /home/tux/graphlab/papers/storage/2018-besta-compressionsurvey.pdf sha256:44a79b057a34a15e87aecab9b824a5d4baa2cfcfd8ac99921d6d0072d9c489d0
read: full
read_parts: [§1–11, Fig. 1–6, Tables 1–4; reference list skimmed for leads only]
retrieved: 2026-11-30
area: r5-storage
cites: [boldi-2004-webgraph, brisaboa-2009-k2trees]
cited_by: [chen-2023-compressgraph]
---
**Problem and contract.** A taxonomy of lossless graph compression, in three dimensions:
areas (§4–§9: web, social, biology, RDF, network, chemistry, geography, VLSI graphs, graph
databases, succinct lower-bound schemes, minimum-arrangement relabeling, remaining
schemes), techniques (§3.1.2: variable-length codes, relabeling, reference encoding with copy
lists, run-length of copy lists, Huffman degree encoding, log encoding, interval encoding, gap
encoding) and features (§3.1.3, §10: dynamic, problem-aware, graph-aware, streaming). It
describes about 450 papers. It reports no measurements of its own and quotes almost no
numbers from the works it lists.

**How it works.** The map is Fig. 1 (p. 4). Succinct and compact schemes are listed with their
size bounds in Tables 2–4 (pp. 23–25); nearly all target planar, k-page or separable graphs,
and the general-graph rows (Raman, Farzan, Fischer) give only asymptotic bounds. The
sections relevant to analytics engines are short: §4.1.4 WebGraph, §4.1.5 hierarchical
(virtual nodes, dense subgraphs, grammars), §6.2.4 Elias–Fano, §8.2 "compression for more
efficient computation", §8.2.1 Ligra+.

**Results, with their conditions.** No numbers. Every claim of speed or size is second hand.
The claims that touch analytics kernels, each to be checked at its primary source:
- Virtual nodes (Buehrer–Chellapilla; Karande et al.): PageRank, HITS, SALSA and
  neighbourhood-size estimates run "in time that depends on the size of the compressed graph"
  (§4.1.5, pp. 11–12). Mining costs O(m log m). Bicliques are frequent in web graphs; the
  survey gives no evidence for social graphs.
- Grammar compression (Maneth–Peternek): reachability in time linear in the grammar
  (§4.1.5, p. 12).
- Elias–Fano adjacency lists: skip to the next neighbour ≥ x in near-constant time, so
  "intersections of neighborhoods" are sublinear (§6.2.4, p. 27). No measurement given.
- k²-trees for BFS/DFS (Granskog–Striger, §8.2, p. 31): only the question is cited.
- Ligra+ (§8.2.1): parallel decode lowers memory pressure. No number.
- Dense-subgraph plus k²-tree or WebGraph+LLP (Hernández–Navarro, §4.1.5, p. 12):
  "outstanding compression ratios and performance of graph accesses". No number.
Left out: any comparison under a memory budget; any kernel timing; social graphs in input
order; byte-aligned SIMD codecs (Stream VByte, SIMD-BP128 are not in the survey at all).

**Limits.** The authors: lossy schemes are out of scope. Ours: the survey sorts by community,
not by access cost, so it cannot rank schemes for scans or traversals. It stops in 2019, so it
misses later analytics-on-compressed-data work. Several categories (RDF dictionaries, De
Bruijn graphs, meshes, chemistry, VLSI, terrain) have no bearing on a general graph engine.

**Takeaways for Everygraph.** Families of the taxonomy that the `.eg` design does not cover
(Everygraph covers gap encoding, a variable-length byte code, Elias–Fano offsets, and
relabeling as planned opt-in compaction):
1. Reference encoding with copy lists or copy blocks, and interval encoding (§3.1.2, §4.1.4).
   Evidence of value for kernels: scan speed only (WebGraph lazy iteration); random access gets
   slower with chain length. See card `boldi-2004-webgraph`.
2. Huffman degree encoding and entropy coding of gaps (§3.1.2, §4.1.1). Size only.
3. k²-trees (§4.1.3, §5.2). Size and in/out-neighbour queries; no kernel evidence.
4. Text and grammar schemes: CSA, Re-Pair, grammar rules (§4.1.2, §4.1.5). Reachability
   claim only.
5. Hierarchical schemes: supernodes, virtual nodes, dense subgraphs (§4.1.5, §8.1). The only
   family with a claim of kernel time proportional to compressed size (PageRank-type
   kernels). It changes the graph seen by the kernel, so results need a transform back.
6. Succinct structures for restricted classes (§6, Tables 2–4). Not applicable: social and
   web graphs are not planar or k-page with small k.
7. Bitmap-based schemes (§5.1, DEX) and Bloom filters (§4.3.1). Size only.
8. Problem-aware compression (§10.1: Shrink, Fan et al. for reachability and pattern queries).
   Query-specific; no general kernels.
9. Dynamic and streaming compression (§10.2–10.3). Out of Everygraph's static scope today.
10. Implicit labeling schemes (§9.2). Theory only.
Only family 5, and the Elias–Fano skip for intersections, carry any claim of value for
analytics kernels beyond size; both are claims, not measurements, in this source. Where it
would go: none directly; snowball to Karande et al. (virtual nodes) and to a
compressed-analytics line (for example CompressGraph) before any ADR. Cheapest test for
family 5: count on orkut and twitter-sym how many edges a greedy biclique miner collapses
(edges removed / m). Below about 10 %, drop it. Risk: virtual nodes change degree-based
kernels (k-core, triangles) and need exact back-transforms to keep D14 bit-identical results.

**Safe claims and do-not-claim.** Citable as a map: a taxonomy of about
450 lossless graph-compression works by area, technique and feature (Fig. 1, §3), with no
measurements of its own. It does not cover Stream VByte or SIMD-BP128. Do not claim: any
speed or size from this survey; its kernel claims (virtual nodes, grammar reachability,
Elias–Fano intersections) are second hand and must be cited at their primary sources.

**Citation leads.** Karande et al., Buehrer–Chellapilla,
Hernández–Navarro, Maneth–Peternek (queue). New: Granskog–Strigér, "A comparison of search
times on compressed and uncompressed graphs" (ref. [207], §8.2), the only kernel-on-k²-tree
lead; Claude–Navarro, "Fast and compact web graph representations" (TWEB 2010). Citer in this
review: chen-2023-compressgraph.

**Decision proposed.** monitor. The survey is a map with no numbers. It shows no family that
Everygraph lacks with measured value for scans or traversals under a memory budget. The two
leads (virtual nodes; Elias–Fano skips) need their primary sources.
