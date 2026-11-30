---
id: vernier-2020-timetreemaps
title: "Quantitative Comparison of Time-Dependent Treemaps"
authors: Eduardo Vernier, Max Sondag, João Comba, Bettina Speckmann, Alexandru Telea, Kevin Verbeek
year: 2020
venue: Computer Graphics Forum 39(3) (EuroVis 2020)
arxiv: 1906.06014
doi: 10.1111/cgf.13989
record: crossref:10.1111/cgf.13989; arxiv:1906.06014
fulltext: https://arxiv.org/abs/1906.06014
local: /home/tux/graphlab/papers/dynamic/2020-vernier-time-dependent-treemaps.pdf sha256:a51ae9882dbea34bc6baa38d1df13ccef39d3b8968c5d448ff571e3903b33b76
code: none checked
read: partial
read_parts: [abstract, §1 contributions (14 algorithms), §3 metrics, state-aware vs stateless discussion]
retrieved: 2026-11-30
area: r9-dynamic
cites: [sondag-2018-stabletreemaps]
cited_by: []
---
**Problem and contract.** Compare rectangular treemap algorithms on time-dependent data
for quality and stability.

**How it works.** 14 algorithms on many datasets; corner travel normalised by the
diagonal, and a data-aware stability score relative to a baseline that keeps the old
structure; algorithms split into state-aware (use the previous layout) and stateless
(§1, §3).

**Results, with their conditions.** State-aware algorithms are stable but their quality
decays over time; no algorithm is best on both (earlier report; summary text confirmed
in §1).

**Limits.** Treemaps, not graphs.

**Takeaways for Everygraph.** The decay of state-aware layouts is the reason a map
update needs a rebuild rule (quality margin or schedule). The two metrics (normalised
travel, baseline-relative stability) are cheap to compute on `.egmap` region discs.

**Safe claims and do-not-claim.** Safe: "State-aware treemaps trade quality for
stability over time (Vernier et al. 2020)." Do not claim a ranking for nested discs.

**Citation leads.** Sondag 2018; Hahn 2014; dynamic circle packing (not found yet).

**Decision proposed.** adopt the metrics for the map-update research issue.
