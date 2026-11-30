---
id: alnaami-2024-saliency
title: Improved visual saliency of graph clusters with orderable node-link layouts
authors: Nora Al-Naami, Nicolas Médoc, Matteo Magnani, Mohammad Ghoniem
year: 2025
venue: IEEE TVCG 31(1), 1028–1038 (IEEE VIS 2024)
doi: 10.1109/TVCG.2024.3456167
record: crossref:10.1109/TVCG.2024.3456167
fulltext: https://arxiv.org/pdf/2408.11673 (author version)
local: /home/tux/graphlab/papers/r10-users/2024-alnaami-saliency.pdf sha256:ad463e4157067378472c2c67d4d8e73b32e27cb2ae65080e6c323ec27db08b07
read: full
read_parts: [§1–6, Figs. 1–12; the supplemental material (OSF kc3dg) not read]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
---
**Found via.** Web search on cluster perception in node-link layouts (2016–2026 addition).

**Problem and contract.** How well do people count clusters in force-directed layouts (LinLog via
ForceAtlas2, Backbone, sfdp) versus orderable node-link layouts (arc, symmetric arc, radial) with
different node orders, as cluster compactness and separability vary?

**How it works.** Prolific, n = 139, laptop/desktop only; network size 50/100/300 between
subjects; 240 static stimuli each (4 visualization types × 60). Synthetic Gaussian random
partition graphs, 3–7 clusters of varied size; within-cluster link probability 0.3/0.6 and two
between-cluster levels. Task: count "friendship groups" (answer 1–8); accuracy = max(0,
1 − |answer − truth| / truth). Participants also drew cluster outlines to check understanding.

**Results, with their conditions.**
- Only for compact, well-separated clusters was LinLog as good as the best (median 100 %). For
  loose and/or inseparable clusters LinLog's median accuracy was 67 %–80% vs 100 % for orderable
  layouts in generation order (§4.2, Fig. 8).
- Backbone and sfdp were less accurate than LinLog in all four conditions; force-layout accuracy
  fell as network size grew (§4.3, "Additional findings").
- One four-cluster graph was counted as five clusters in LinLog and six in radial (Fig. 6).

**Limits.** "GEN" order is the generator's order, which encodes the true clusters; the fair
comparisons are with OLO and CR orders, where gains are smaller and mixed (Figs. 9–10). Synthetic
graphs; the authors note some loose/inseparable graphs may contain no real clusters, so
"accuracy" there may reward seeing a structure that is weak. Counting is one task.

**Takeaways for Everygraph.**
- *People do not reliably see community structure in force layouts* once it is loose or poorly
  separated — the common real case. Everygraph does not ask readers to see communities: it draws
  them as bubbles from Leiden. The risk is reversed: the map shows clean groups even when the
  graph only weakly supports them. This supports m5-12's per-level strength and argues for a
  visible weak-level mark (see venturini-2021-networks).
- *Ordered views reveal clusters better.* The Connections matrix in spectral order of coupling is
  the ordered view Everygraph already has; the evidence favours keeping it one click from the map.
- Layout comparison itself is r4-maps' topic.

**Safe claims and do-not-claim.** Safe: "in a crowdsourced study, counting clusters in
force-directed layouts was accurate only when clusters were compact and well separated". Do not
claim orderable layouts beat force layouts in general (GEN order leaks the answer).

**Citation leads.** Okoe, Jianu, Kobourov 2019 (node-link vs matrices, crowdsourced); Nobre et al.
2020; Abdelaal et al. (bipartite vs matrix cluster detection); Meidiana et al. (cluster-faithfulness
metric) — layout metrics belong to r4-maps.

**Decision proposed.** adopt (as evidence for m5-12's strength marking and for keeping the ordered
matrix close).
