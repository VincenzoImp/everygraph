---
id: angelini-2018-pvareview
title: "A Review and Characterization of Progressive Visual Analytics"
authors: Marco Angelini, Giuseppe Santucci, Heidrun Schumann, Hans-Jörg Schulz
year: 2018
venue: Informatics 5(3):31 (MDPI)
doi: 10.3390/informatics5030031
record: crossref doi:10.3390/informatics5030031
fulltext: https://www.mdpi.com/2227-9709/5/3/31/pdf
local: /home/tux/graphlab/papers/r4-maps/2018-angelini-pvareview.pdf sha256:1abc244320ba116f33d70753c72f925307879659824f3ac530939ff3bc5b8328
code: none
read: partial
read_parts: [abstract, §1, §3 (review procedure), §4 (characterization: reasons, benefits, challenges) skimmed, §5–5.1 (45 requirements, process-driven grouping)]
retrieved: 2026-11-30
area: r4-maps
cites: [fekete-2016-progressive]
cited_by: []
---
**Problem and contract.** Consolidate the scattered definitions and requirements of
progressive visual analytics (PVA).

**How it works.** A review of PVA publications; a characterization by reasons, benefits
and challenges; 45 requirements collected from eight sources (Hellerstein 1999, Hetzler
2005, Chandramouli 2013, Ferreira 2014, Stolper 2014, Mühlbacher 2014, Turkay 2017,
Badam 2017; Appendix A1), grouped by data, processing, visualization and interaction
(§5.1), and nine recommendations (one per benefit).

**Results.** A consolidated list; no new experiment.

**Limits.** Secondary; the requirements carry the weight of their sources.

**Takeaways for Everygraph.** The requirement groups give the acceptance checklist for
any progressive feature we add: visual feedback about the running process and its
stability; the ability to stop, steer or reprioritize; meeting human time constraints;
and signalling when a partial result is still unstable. Our ux-contract § 4 already
covers feedback and stopping; "stability of the current result" is the part to add if
anything approximate is ever shown before it is exact (synthesis § 5).

**Safe claims and do-not-claim.** Safe: "a 2018 review collects 45 PVA requirements from
eight sources". Do not cite it as evidence that progressive views help users (that is
Zgraggen 2017, still queued).

**Citation leads.** Mühlbacher et al. 2014 (opening the black box, TVCG); Turkay et al.
2017 (designing progressive and interactive analytics, TVCG); Badam et al. 2017
(InsightsFeed); Stolper 2014 (missing.md M6).

**Decision proposed.** adopt as the checklist for progressive features.
