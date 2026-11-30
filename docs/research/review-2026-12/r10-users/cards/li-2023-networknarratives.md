---
id: li-2023-networknarratives
title: "NetworkNarratives: data tours for visual network exploration and analysis"
authors: Wenchao Li, Sarah Schöttler, James Scott-Brown, Yun Wang, Siming Chen, Huamin Qu, Benjamin Bach
year: 2023
venue: CHI 2023 (Proceedings of the CHI Conference on Human Factors in Computing Systems)
doi: 10.1145/3544548.3581452
record: crossref:10.1145/3544548.3581452
fulltext: https://arxiv.org/pdf/2303.06456 (v1)
local: /home/tux/graphlab/papers/r10-users/2023-li-networknarratives.pdf sha256:c7f3f3dd4e4100e1b272ab5c3ab4c14160020031658024c742d2594cb0f19eaf
read: partial
read_parts: [abstract, §1, §3 (method, interviews, goals G1–G6), §4 first half (tour list), §7 (expert and novice studies), §8 results start, limitations and discussion; interface §5–6 skimmed]
retrieved: 2026-11-30
area: r10-users
cites: [alkadi-2022-barriers, lee-2006-graphtasks]
cited_by: []
---
**Problem and contract.** Free-form network tools leave novices without strategy and cost
experts repeated manual steps. The paper proposes "data tours": scripted slide sequences
of templated facts about a given network.

**How it works.** Method (§3.1): review of task taxonomies (102 facts tagged, "too
ambiguous" as a taxonomy), review of published analyses, and one-hour interviews with 5
network analysts (archaeology, history, health, two social scientists). Ten tours (§4):
network overview, subgraph overview, community exploration, centrality, subgraph
comparison, compare two nodes, ego network, and others. Facts are templates filled from
the data ("This network has N nodes"), shown as node-link slides with captions.

**Results, with their conditions.**
- Interviews (§3.2): all 5 switch between tools (igraph, tidygraph for metrics; Visone,
  Gephi for pictures; GIS; own scripts); they export subnetworks and lose track of them,
  and an export "cannot easily be linked back to its context"; social scientists start
  from global metrics, historians from nodes, ego networks and time slices.
- Expert study: 8 analysts (the 5 plus 3), one-hour think-aloud sessions on own data;
  qualitative only.
- Novice study: 14 postgraduates, within-subject, Tours vs free-form, 10 min each, small
  networks (25 nodes / 600 links; 786 nodes / 10,000 trips) (§7.2). Novices visited 31.1
  slides on average, about 17 s each; spent 8:48 with tours vs 5:00 free-form; rated tours
  +3.71 on an 11-point "learned more in less time" scale (Fig. 4g); tours "well
  communicated" 4.71/5 (Fig. 4e). No accuracy measure, by design.

**Limits.** 5 + 8 experts, 14 novices; small networks; self-rated outcomes; time spent is
not efficiency; possible demand effects (the authors note a mindset effect). Motif facts
dropped for cost. Not tested beyond tens of thousands of links.

**Takeaways for Everygraph.**
- The interview finding "exports lose their link to the main network" is what our design
  avoids: `subgraph` is a view of the same graph, `m.selection` maps back, region ids are
  stable (m4-06). Cite as outside support; nothing to build.
- Tool switching between metrics and pictures is the gap our Python + map pair closes
  (same file, same ids). Same message as Alspaugh's recommendation 1.
- Tours themselves: a templated "facts" sequence is cheap for us because every fact is an
  exact number we already compute (counts, densest region, top nodes, strongest link). An
  "overview" fact list could feed the caption, `info`, and the MCP "region card"
  (earlier review challenge 8). But Alspaugh's analysts distrust automatic insight, and
  the novice gain here is self-rated. Do not build tours for 0.1; keep a fact template
  list as the content of `info` and the region card.
- Novices lack goals (G1, citing AlKadi): supports the m5-12 "questions to ask" page.

**Safe claims and do-not-claim.** Safe: "five interviewed network analysts all switched
between metric and visualization tools (Li et al. 2023)". Do not claim tours improve
analysis; no accuracy or insight quality was measured.

**Citation leads.** The Vistorian; DataShot (fact sheets); Shu et al. 2024 pattern
explanation (arXiv 2408.01272); Yang and Goodwin 2019 what-why analysis of expert
interviews.

**Decision proposed.** defer tours; adopt the fact list as content for `info` and the
region card.
