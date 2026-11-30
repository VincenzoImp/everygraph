---
id: swh-2024-graph
title: "Software Heritage graph dataset: compressed graph exports (2024)"
authors: Software Heritage
year: 2024
venue: dataset documentation (docs.softwareheritage.org/devel/swh-dataset/graph/dataset.html; datasets.softwareheritage.org/graphs/compressed/)
doi: none
record: web page (behind an Anubis anti-bot wall on 2026-11-30; numbers from a web-search excerpt of that page)
fulltext: https://docs.softwareheritage.org/devel/swh-dataset/graph/dataset.html
local: none
read: secondary
read_parts: [search excerpt of the dataset page: 2024-05-16 export counts and sizes; Di Cosmo and Zacchiroli 2023 arXiv 2310.10295 §1.2 for sizes and costs]
retrieved: 2026-11-30
area: r8-scale
cites: [boldi-2020-swhgraph]
cited_by: []
---
**Problem and contract.** The public graph exports of the Software Heritage archive.

**Results, with their conditions (secondary).** 2024-05-16 export: 38,977,225,252 nodes and
604,179,689,399 edges; ORC tables 18 TiB; compressed export 11 TiB (this includes more
than the bare BV graph). Later exports 2024-08-23 and 2024-12-06 exist; the 2024-12-06
export switched its MPH to PTHash and dropped Java support. Di Cosmo and Zacchiroli
(arXiv 2310.10295, §1.2): the ORC dataset is 11 TiB (2022-12 export, 13 B files, 2.7 B
commits); "the full compressed graph dataset can be exploited using medium range server
grade machines" under 10 k USD.

**Limits.** Not read at the primary page (anti-bot wall). The BV graph's own size per
export is not confirmed here.

**Takeaways for Everygraph.** The node count (39 B) needs u64 ids; the edge count
(604 B) is about 5× the WDC page graph. It is the largest public real graph we know of,
and the only real one above 2^32 nodes found in this review. The owner, or a coordinator
with a browser, should read the dataset page and record: BV graph size, licence, and
download method (S3, no account needed per the excerpt).

**Safe claims and do-not-claim.** Safe, with the "secondary" label: the 2024-05-16 counts.
Do not claim sizes of the BV files.

**Citation leads.** swh-graph documentation; Pietri et al. EMSE 2020 (arXiv 2011.07824).

**Decision proposed.** monitor (verify at the primary source; listed in missing.md).
