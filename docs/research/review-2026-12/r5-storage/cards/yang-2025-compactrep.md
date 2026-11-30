---
id: yang-2025-compactrep
title: "Space-Efficient Compact Representations for Graph Analytics"
authors: Boyu Yang, Lingfei Zheng, Xiang Lian, Weiguo Zheng
year: 2025
venue: ICDE 2025, pp. 3411–3424
doi: 10.1109/ICDE65448.2025.00255
record: crossref:10.1109/ICDE65448.2025.00255
fulltext: owner download (IEEE Xplore, Sapienza licence), 2026-11-30
local: /home/tux/graphlab/papers/r5-storage/2025-yang-compactrep.pdf sha256:d528b1a9c69af17300564786a787a55e51ab4f328764537ec68848c306b793b8
code: https://github.com/Byy-0024/CompGraphRep (not cloned)
read: full
read_parts: [§I–VII, Lemmas 1–6, Theorems 1–4, Algs. 1–2, Tables I–V, Fig. 4 text]
retrieved: 2026-12-01
area: r5-storage
cites: [boldi-2004-webgraph, chen-2023-compressgraph, besta-2018-compressionsurvey, brisaboa-2009-k2trees]
cited_by: []
---
**Problem and contract.** Undirected, unweighted graphs. Two representations that need no
decoding: UI (every maximal run of consecutive ids as a [left, right] pair) and HVI (runs of
width ≥ 2 as pairs, single ids as is; 32-bit elements, top two bits mark boundaries). Size is
given relative to the plain adjacency list ("compactness").

**How it works.** Size of UI under an order φ is 4m − 2·Σ|N(φ⁻¹(i)) ∩ N(φ⁻¹(i+1))| (Lemma 2):
consecutive ids with shared neighbours make runs. Minimising it is Max-Hamiltonian-path on
the complete graph weighted by common-neighbour counts (Theorem 1, NP-hard). Method: keep the
k heaviest weights per vertex (O(kn) edges, Theorems 3–4 give approximation ratios), estimate
weights by length-2 random walks (Alg. 2), then run a Max-HPP heuristic (Greedy, matching,
Serdyukov). Kernels replace neighbour loops by run loops; intersection as in Roaring.

**Results, with their conditions.** Xeon E5-2640, 220 GB, RTX A6000. 15 graphs (Table II),
mostly web, scientific and brain graphs; social: Catster (avg degree 73), LiveJournal; LDBC:
Wiki-Talk, Datagen.
- Average compactness, native order: UI 78.26%, HVI 49.58%; Greedy order: UI 54.68%, HVI
  35.42% (Table III). The averages are carried by web and dense graphs (Uk-2005 2.71%, TSOPF
  0.87%).
- **Social and LDBC graphs gain little** (Table III, HVI with Greedy): LiveJournal 80.98%
  (native 91.56%), Wiki-Talk 83.48% (native 79.85% is better), Datagen 85.41%. On
  LiveJournal the structural compressors do no better: CompressGraph keeps 89.12% and VMiner
  92.68% of the adjacency list.
- Edge dropping is needed: without it the weight graph grows 33× (Bnu) to 1.6 × 10⁶× (Ip,
  25 TB) (Table IV).
- Speed-ups of HVI over CSR are in bar charts only (Fig. 4); greedy order over native order
  up to 10.44× (CPU) per domain (Table V). Reorder and construction times are "in the
  repository", not in the paper.

**Limits.** Sizes count 32-bit elements, so HVI on LiveJournal (81% of 32 bits ≈ 26 bits per
entry, arithmetic) is far above our codec 0 (15–18 bits per entry, synthesis § 5). No reorder
time in the paper. Undirected only.

**Takeaways for Everygraph.** One new fact for synthesis § 3: the first measured rule-based
(CompressGraph) and biclique (VMiner) sizes on a social graph, LiveJournal, are 89% and 93% of
the adjacency list (Table III). That is far below the 25% threshold § 3 set for revisiting
computational compression. Interval runs (WebGraph's intervals) also give little on social
graphs; our gap codec already exploits the same runs at a lower cost.

**Safe claims and do-not-claim.** Safe: on LiveJournal, CompressGraph kept 89.12% and VMiner
92.68% of the adjacency list's entries, and the best HVI order 80.98% (Table III, ICDE 2025).
Do not claim: HVI speed-ups (bars only) or reorder times (not in the paper).

**Citation leads.** VMiner (biclique virtual nodes); the CompGraphRep repository for times.

**Decision proposed.** reject as a representation; the LiveJournal numbers close the § 3
question for social graphs (monitor only for web graphs).
