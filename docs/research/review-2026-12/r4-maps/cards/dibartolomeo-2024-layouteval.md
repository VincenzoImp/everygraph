---
id: dibartolomeo-2024-layouteval
title: "Evaluating Graph Layout Algorithms: A Systematic Review of Methods and Best Practices"
authors: Sara Di Bartolomeo, Tarik Crnovrsanin, David Saffo, Eduardo Puerta, Connor Wilson, Cody Dunne
year: 2024
venue: Computer Graphics Forum
doi: 10.1111/cgf.15073
record: unpaywall doi:10.1111/cgf.15073 (OA copies: Wiley pdfdirect, OSF ms27r)
fulltext: https://osf.io/ms27r/download
local: /home/tux/graphlab/papers/r4-maps/2024-dibartolomeo-layouteval.pdf sha256:710469a9e0a6d5d1cdbe957399f456c755d9ab12bda5ae1c2faba67dda4db318
code: website https://visdunneright.github.io/gd-comp-eval/ (not read)
read: partial
read_parts: [abstract; the recommendations on evaluation type (around "Quantitative Aggregated or Quantitative Individual … supplement with a case study"), graph features and "large" graphs, dataset reporting, metric choice]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: []
---
**Problem and contract.** A systematic review of how graph layout papers evaluate their
algorithms: evaluation types, metrics, datasets, reporting.

**How it works.** Coding of the surveyed papers by evaluation type (quantitative
aggregated/individual, case study, visual comparison, user study), graph features,
datasets and metrics.

**Results, with their conditions.** Running time is reported in 84.2 % of papers tagged
"large" against 53 % overall; "large" ranges from 256 nodes to 7.5 M nodes in the corpus;
large-graph papers report edge length or stress, rarely crossings (section on graph
features). 31 papers include user studies. Recommendations: combine a quantitative
evaluation with a case study or a visual comparison; report datasets in a table with
nodes and edges; use metrics of the methods compared against; share materials (sections
on recommendations).

**Limits.** Prescriptive guidance, not a benchmark; it does not define benchmarking rules
("it does not aim to define specific benchmarking guidelines").

**Takeaways for Everygraph.**
- Our layout evidence (ADR 0017; FINDINGS § M1-18) already mixes quantitative metrics
  (NP, Spearman, edge ratios) and screenshots, and compares on the competitors' metrics:
  this review supports that method. Missing by its standard: dataset diversity (two
  social graphs only) — the same gap as sota-2026-11-26 G2 (geometric graphs with ground
  truth). Where: the ADR 0017 trigger and #24.
- No evaluation in the corpus is of a nested, zoomable map at 10⁸–10⁹ nodes; our
  evaluation must define its own measures (popping census, omission counts, first-view
  bytes) and say so.

**Safe claims and do-not-claim.** Safe: "a 2024 systematic review recommends combining
quantitative metrics with a case study or visual comparison". Do not claim it endorses
any metric for maps.

**Citation leads.** The gd-comp-eval website corpus; Kruiger et al. (tsNET) as a
reporting example; stress normalization papers (Smelser 2024, Wang 2024; earlier review).

**Decision proposed.** adopt as the evaluation checklist for #21/#67 reporting.
