---
id: kandel-2012-enterprise
title: "Enterprise data analysis and visualization: an interview study"
authors: Sean Kandel, Andreas Paepcke, Joseph M. Hellerstein, Jeffrey Heer
year: 2012
venue: IEEE TVCG 18(12):2917–2926 (VAST 2012)
doi: 10.1109/TVCG.2012.219
record: openalex:W2044102377
fulltext: http://vis.stanford.edu/files/2012-EnterpriseAnalysisInterviews-VAST.pdf (author group copy)
local: /home/tux/graphlab/papers/r10-users/2012-kandel-enterprise.pdf sha256:49652c9ea53b64f429b0285a853fd4a60aba0ca3b08019987a0c0782b06683fe
read: full
read_parts: [§1–8, Fig. 1]
retrieved: 2026-11-30
area: r10-users
cites: [amar-2005-lowlevel]
cited_by: [alspaugh-2019-futzing, li-2023-kgpractice, brehmer-2013-typology]
---
**Problem and contract.** How analysis happens inside companies, and where tools fail.
Not about graphs: tabular and log data.

**How it works.** Semi-structured interviews with 35 analysts (26 men, 9 women) from 25
organisations in 15 sectors, recruited through personal networks, mostly in Northern
California; 1–4 people per interview, 45 min to 2 h, notes (not transcripts); iterative
coding (§3). The authors say the goal is "to characterize the space … not to quantify
the prevalence" (§3.1).

**Results, with their conditions.** Counts are out of 35:
- Archetypes: hackers, scripters, application users (§4.1). Six hackers saw interactive
  visualization tools as reporting tools, not exploration tools.
- Process: discover, wrangle, profile, model, report (§5), iterative and non-linear (§5.6).
- Pain points: finding data 17; coded fields 16; semi-structured input 23; integration
  23; missing data 22; feature selection 20; scale 31 ("existing … tools … did not scale",
  §5.4.2); communicating assumptions 17; static reports 17; moving data between tools 16.
- Collaboration: hard to find others' intermediate products 18; code seen as throw-away
  25; dead ends leave no trace (§4.3.3).
- Design implications (§7): connect to existing data, scale through aggregation and
  approximation, bridge programming skill, and capture metadata "at natural annotation
  points" such as file names.

**Limits.** Convenience sample, one region, notes not recordings; counts from coding
without reliability figures; 2012 tools. Not graph analysts.

**Takeaways for Everygraph.** The process model maps well onto our surfaces:
- Discover/wrangle: `ingest` with typed options and a plan card; story 6 joins via
  Arrow without copies — level with implication 7.1 (limit data migration, 16/35).
- Profile: `info` and `degrees`; no distribution view and no data-quality summary (missing
  weights, duplicate edges, self-loops counted). `ingest` already decides duplicates and
  self-loops; printing the counts it saw is cheap (m2 ingest report or `info`). Test: ingest
  transfers with `--duplicates events` and check the summary states how many duplicates
  and self-loops it found.
- Model: algorithms.
- Report: the shared map with its caption and "about this map" panel answers "communicating
  assumptions" (17/35): parameters, modularity, omissions travel with the map. That is a
  strength; keep "no export without caption" (m5-12 acceptance).
- Static reports (17/35) that cannot be re-run: our `.egmap` is static too; what lets a
  reader check it is determinism (D14) plus provenance. A "re-run this map" line (the
  command and versions) in "about this map" would close it. Cost small; must obey
  `reveal` (no file paths in a summary map; earlier review challenge 1).
- Natural annotation points: the map export and the `--out` name are such points; nothing
  records a note there. Lead for the annotation question, low priority.

**Safe claims and do-not-claim.** Safe: "31 of 35 enterprise analysts said tools did not
scale to their data (Kandel et al. 2012, §5.4.2)". Do not apply its counts to graph
analysts.

**Citation leads.** Kandogan et al. 2014 (34 business analysts); Fisher et al. 2012
(analysts on cloud data); Kim et al. 2016 (data scientists at Microsoft); Fink et al.
(cyber-security analysts).

**Decision proposed.** adopt (re-run line and ingest quality counts as small additions to
existing issues).
