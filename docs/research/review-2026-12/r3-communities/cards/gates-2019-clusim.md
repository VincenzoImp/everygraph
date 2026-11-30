---
id: gates-2019-clusim
title: Element-centric clustering comparison unifies overlaps and hierarchy
authors: Alexander J. Gates, Ian B. Wood, William P. Hetrick, Yong-Yeol Ahn
year: 2019
venue: Scientific Reports 9:8574
doi: 10.1038/s41598-019-44892-y
fulltext: https://www.nature.com/articles/s41598-019-44892-y.pdf
local: /home/tux/graphlab/papers/r3-communities/2019-gates-clusim.pdf sha256:25a3a943c2ae79e58c0a8d39ab8aa8e2618f3e352cfe662c24d6f9d9ed970a6b
code: CluSim (Python; not read)
read: full
read_parts: [whole main text: bias examples (Figs. 1–2), element-centric framework (Eq. 1–8, Fig. 3), applications (Figs. 4–5), Summary; Supplementary Information not read]
retrieved: 2026-11-30
record: openalex (citegraph r3-communities-seeds-quality.tsv)
cites: [lancichinetti-2008-lfr]
cited_by: []
area: r3-communities
---
**Problem and contract.** Common similarity measures (NMI, ARI, Jaccard, F, FM, ONMI) are biased by cluster count and size skew, and none handles hierarchies well.

**How it works.** Build the element–cluster affiliation graph (hierarchy levels weighted by e^{r·l}), project it to elements, run personalized PageRank (α = 0.9) per element, compare the two affinity vectors by a corrected L1; the score is the mean over elements (Eq. 5–6). For flat partitions the affinity has a closed form (Eq. 4): it depends only on the sizes of the element's clusters, so each element's score needs |A(i)|, |B(i)| and |A(i) ∩ B(i)| [I: from Eq. 4–5]. Per-element "frustration" over a set of clusterings (Eq. 8) marks elements that runs cannot agree on.

**Results, with their conditions.** Synthetic tests on 1,024 elements (100 runs): only the element-centric score behaves as intended in all three bias scenarios; NMI rises with the number of clusters, ARI and ONMI hit 0 under partial shuffling. Applications are small (Facebook100 colleges, 48 brain networks).

**Limits.** Hierarchical and overlapping cases need PPR per element, expensive at 10^9 nodes; the "intuition" it is tuned to is the authors' choice.

**Takeaways for Everygraph.** (1) For seed comparison and rebuild comparison (m4-05, m4-06), the flat-partition element score is O(n) with a contingency count and gives a per-node stability map; per-node frustration across seeds is exactly "which nodes the map should mark as unstable" [I]. (2) NMI should not be the protocol's headline similarity across hierarchy levels (it rewards more clusters). Where: synthesis § 4 protocol; m4-07 hierarchy comparison.

**Safe claims and do-not-claim.** Safe: "NMI is biased toward clusterings with more clusters; element-centric similarity avoids the three tested biases on 1,024-element examples". Do not claim it scales to hierarchies at our size.

**Citation leads.** CluSim package; Bassett et al. nodal association matrix; Newman–Cantwell–Young reduced mutual information.

**Decision proposed.** adopt (flat element-centric score and per-node frustration in the protocol; NMI only beside it).
