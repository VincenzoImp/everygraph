---
id: yoghourdjian-2021-scalability
title: Scalability of network visualisation from a cognitive load perspective
authors: Vahan Yoghourdjian, Yalong Yang, Tim Dwyer, Lee Lawrence, Michael Wybrow, Kim Marriott
year: 2021
venue: IEEE VIS 2020 (TVCG 27(2))
doi: 10.1109/TVCG.2020.3030459
record: crossref:10.1109/tvcg.2020.3030459
fulltext: https://arxiv.org/abs/2008.07944 (v1, preprint)
local: /home/tux/graphlab/papers/r10-users/2021-yoghourdjian-scalability.pdf sha256:561ce333a4bad395c7ab0c3966fd7719bc28d9b02083be4b747790deb092351a
read: full
read_parts: [abstract, §1–8, Fig. 1–7, Table 1; §6 feature regression read quickly]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
---
**Problem and contract.** At what size and density does a node-link diagram stop working
for a task that needs the topology? Found by a keyword search for evaluated large-graph
work (searches-tools.md); r4-maps has no card for it.

**How it works.** Lab study, 22 participants (14 men, 8 women; all with a computer-science
background; 9 often meet node-link diagrams and shortest paths). Task: count the nodes on
the shortest path between two highlighted nodes, or answer "unsure". Stimuli:
Barabási–Albert graphs, 25–175 nodes in steps of 25, density (edges/nodes) 2, 4, 6, two
graphs per cell = 42 plus 3 training; WebCola force layout; static SVG, **no interaction**
(§3). Measures: accuracy, time, 9-point difficulty, pupil dilation, heart-rate variability,
32-channel dry EEG.

**Results, with their conditions.**
- Wrong or unsure more than 50% of the time for ≥ 100 nodes at density 2, ≥ 75 nodes at
  density 4, ≥ 50 nodes at density 6; at density 6 and ≥ 75 nodes accuracy is about
  16.67%, chance level (§4.1, Fig. 5).
- Repeated-measures correlation of node count with difficulty r_rm(901) = 0.71, 95% CI
  [0.67, 0.74]; with error (unsure weighted 2) 0.55 [0.50, 0.59] (§4.1).
- Physiological load first rises with hardness, then falls (participants appear to give
  up); correlations with hardness are weak, e.g. pupil 0.09 [0.01, 0.17] (Table 1).
- Global layout features (e.g. crossings) mattered more than features of the path (§6).

**Limits.** One task, one graph model, one layout, no interaction (the authors say interactive
highlighting as in Ghoniem et al. was deliberately removed). Students and staff with CS
background. EEG noisy, 20 of 22 usable. Unsure-weighting chosen after looking at the
correlation (sensitivity check reported in supplement, not read).

**Takeaways for Everygraph.**
- Supports D25 / "links drawn for the selection only" and the decision to *compute* paths
  (story 3, "avoid hubs") rather than let users trace them: even 100-node sparse drawings
  defeat visual path-finding. Level, with evidence now.
- Gives a number for m9-16 (local topological view): a re-laid selection meant for reading
  paths should stay under about 50–100 nodes depending on density, or highlight the
  computed path. State a cap in m9-16 and cite this paper; the cap is a design guide, not a
  measured limit for Everygraph's interactive view.
- Do not use it to judge the map itself: the map shows regions, not node-link diagrams.

**Safe claims and do-not-claim.** Safe: "for static node-link drawings of scale-free graphs,
22 participants failed shortest-path tasks more than half the time beyond 50–100 nodes
(Yoghourdjian et al. 2021)". Do not generalize to interactive views or to other tasks.

**Citation leads.** Ghoniem et al. 2005 (matrix vs node-link); Ware et al. 2002 (path
cognitive cost); Yoghourdjian et al. 2018 survey of 152 node-link studies' graph sizes;
Okoe et al. 2018 (node-link vs matrix, 864 crowd participants).

**Decision proposed.** adopt as evidence; add a size cap note to m9-16.
