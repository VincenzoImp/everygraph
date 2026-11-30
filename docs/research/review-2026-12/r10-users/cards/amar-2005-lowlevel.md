---
id: amar-2005-lowlevel
title: Low-level components of analytic activity in information visualization
authors: Robert Amar, James Eagan, John Stasko
year: 2005
venue: IEEE Symposium on Information Visualization (InfoVis 2005), pp. 111–117
doi: 10.1109/INFVIS.2005.1532136
record: openalex:W4237375617
fulltext: none read; author copy at https://faculty.cc.gatech.edu/~stasko/papers/infovis05.pdf timed out on five tries (2026-11-30)
local: none
read: secondary
read_parts: [the ten tasks and their definitions as reproduced in lee-2006-graphtasks Table 1 and pretorius-2014-mvntasks §3.1]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [lee-2006-graphtasks, brehmer-2013-typology, pretorius-2014-mvntasks, saket-2014-grouptasks, kandel-2012-enterprise]
---
**Problem and contract.** Ten primitive analysis tasks, taken (per the citing papers) from a
corpus of questions about tabular data. Lee et al. (§3) and Pretorius et al. (§3.1) list
them: retrieve value, filter, compute derived value, find extremum, sort, determine range,
characterize distribution, find anomalies, cluster, correlate.

**How it works.** Not read. Per Lee et al. §1, "extracted from a corpus of questions about
tabular data". The method details (who wrote the questions, how many) are not verified here.

**Results, with their conditions.** None verified. Lee et al. note the last three tasks
(anomalies, cluster, correlate) have no ground-truth answer that is easy to compare with a
user's answer (§3).

**Limits.** Read through two citing papers only. Kandel et al. (§2) say the taxonomy is
mostly inside their "profile" and "model" phases and does not cover discovery, wrangling or
reporting. Brehmer and Munzner (§2) classify it as low-level: it says how, not why.

**Takeaways for Everygraph.** The ten tasks on our surfaces: retrieve value (inspection
panel; any table), filter (`filter`, `window`, CLI `VIEW`; viewer time strip), compute
derived value (every `run`/method; Polars on tables), find extremum and sort (`top`,
`--top`; panel's ranked connections), determine range and characterize distribution (no
surface: the degree histogram is left to the table library, `docs/api-sketch.md` § 7,
#183; the viewer shows no distributions), find anomalies (no dedicated surface), cluster
(`communities`, the map), correlate (none; table library). The gap is the distribution
tasks in the viewer, which Kandel's "profile" phase also needs. It goes to the coverage
table; a decision needs a better source than this one.

**Safe claims and do-not-claim.** Safe: naming the ten tasks with a citation. Do not claim
anything about the method or its sample until the paper is read.

**Citation leads.** Amar and Stasko 2005, "Knowledge precepts" (TVCG 11(4)), the
high-level tasks Pretorius quotes.

**Decision proposed.** monitor; read the full text if the author copy comes back (listed in
missing-tasks.md).
