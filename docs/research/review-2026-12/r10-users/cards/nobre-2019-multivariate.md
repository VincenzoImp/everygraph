---
id: nobre-2019-multivariate
title: The state of the art in visualizing multivariate networks
authors: Carolina Nobre, Miriah Meyer, Marc Streit, Alexander Lex
year: 2019
venue: EuroVis 2019 STAR (Computer Graphics Forum 38(3))
doi: 10.1111/cgf.13728
record: crossref:10.1111/cgf.13728
fulltext: https://osf.io/upbm2 (author preprint, submitted version)
local: /home/tux/graphlab/papers/r10-users/2019-nobre-multivariate.pdf sha256:bfdd6d3a495ccbcf2a96228e30c23db677ca900483a44ba12338384b419bbeb1
read: partial
read_parts: [abstract, §1, §3, §4 (tasks, Table 1 caption), §5.4 data operations, §6 methodology, §8 evaluation, §9 guidelines, §10; §5.1–5.3 and §7 skimmed; Table 2 not read cell by cell]
retrieved: 2026-11-30
area: r10-users
cites: [vanham-2009-doi, pretorius-2014-mvntasks, lee-2006-graphtasks, brehmer-2013-typology, lam-2012-scenarios]
cited_by: []
---
**Problem and contract.** Networks with node and edge attributes need both topology and
attributes shown. The STAR builds a typology of techniques (layouts, view operations,
layout operations, data operations), a task typology, and surveys evaluation. r4-maps has
no card for it; this card covers only tasks and evaluation, as asked.

**How it works.** Corpus of 210 papers (1991–2018) from VIS and EuroVis proceedings, an IEEE
keyword search and citation chasing (§6.2). The first author coded application area and
evaluation method (closed set from Lam et al.'s seven scenarios), then techniques until
saturation (§6.3). Technique scores in Table 2 (0–3) come from independent scoring by the
four authors and a consensus discussion (§6.4).

**Results, with their conditions.**
- Tasks (§4): any multivariate-network task = one of two basic tasks — topology for given
  attributes (TgA) or attributes for a given topology (AgT) — on one of five targets: a
  node or edge, neighbours, a path, a cluster, a (sub)network. Example decomposition:
  "average income of people linked to University of Utah" = find node (TgA) → adjacency →
  average attribute over neighbours (AgT).
- Observed workflow: social network analysis tools "tend to first focus on topology-only
  tasks, followed by attribute tasks on the selected topological structures" (find
  communities, then study their attributes). TgA is "frequently supported by query or
  filter operations, instead of being a purely visual task" (§4).
- Query first, then expand from a seed, often with degree of interest, is "a hallmark" of
  large-graph approaches (§5.4.2).
- Evaluation in the corpus (§8): use cases 63%, controlled experiments 28%, case studies
  15%, usability studies 15%, theoretical 8%, algorithmic 4%, heuristic evaluation 0%.
  Use cases often use toy data (movies, Les Misérables).
- Scale (§9): multivariate techniques "typically do not scale to networks with over 1,000
  nodes" when showing attributes and topology together; aggregation or query-first are
  the ways out.
- Future work (§10): "No studies have rigorously investigated the benefits and trade-offs
  of different MVN techniques with respect to certain tasks and datasets."

**Limits.** Coding by one author; percentages are of papers that may use several methods;
no inter-rater check on evaluation codes. Table 2 scores are expert opinion, not
measurements. Size classes count nodes *displayed* ("large" = over 1,000), far below
Everygraph's scale.

**Takeaways for Everygraph.**
- The TgA/AgT pair is a compact checklist for the viewer: Everygraph supports AgT on
  regions (inspection panel: counts, strongest links; colour by attribute in m5-13) and
  partly TgA (search by id; colour by attribute; filters in M7). Missing TgA in the viewer
  for 0.1: "find the regions where attribute X is high" except visually by colour. A
  sortable list of children by an attribute summary would cover it (m5-13 already stores
  per-region summaries). Small.
- Evidence base for viewer claims is thin across the whole field: 63% of papers evaluate
  by use case. Everygraph's m5-06 rule (formative agent checks, no published rates without
  n ≥ 20) is stricter than the field norm. Level or ahead.

**Safe claims and do-not-claim.** Safe: "in a corpus of 210 multivariate-network papers,
63% were evaluated by use cases only or among others, and no study compared techniques by
task (Nobre et al. 2019)". Do not cite Table 2 scores as measured performance.

**Citation leads.** Pretorius et al. 2014 (carded); Juniper (Nobre, Streit, Lex 2019,
query-first tree + DOI); Pathfinder (Partl et al. 2016); Graffinity (Kerzner et al. 2017);
companion site vdl.sci.utah.edu/mvnv.

**Decision proposed.** monitor; use the TgA/AgT pair when writing the m5-06 task list.
