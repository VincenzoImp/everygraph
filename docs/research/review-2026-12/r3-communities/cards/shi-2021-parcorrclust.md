---
id: shi-2021-parcorrclust
title: Scalable Community Detection via Parallel Correlation Clustering
authors: Jessica Shi, Laxman Dhulipala, David Eisenstat, Jakub Łącki, Vahab Mirrokni
year: 2021
venue: PVLDB 14(11)
doi: 10.14778/3476249.3476282
arxiv: 2108.01731
fulltext: (the copy at local)
local: /home/tux/graphlab/papers/communities/2021-shi-parcorrclust.pdf sha256:73317d9f08bf290db72a63545c37f10112fcdf8ba11f8602e46ae439a37e0635
code: none read here
read: secondary
read_parts: [§3.2 and §4 read by the first review]
retrieved: 2026-11-30
record: openalex W3196292518
cites: []
cited_by: []
area: r3-communities
---
Parallel LambdaCC/modularity in GBBS; synchronous moves lose 0.0015–5.84% against asynchronous and are up to 2.5× slower; speed-up over NetworKit mainly from parallel sort-based compression. **Takeaway.** Sort-based contraction is the parallel form of our bucket aggregation (m4-03, m4-04). 
**Safe claims and do-not-claim.** Safe: the 0.0015–5.84% synchronous loss (§4.2). Do not quote their NetworKit speed-up as ours.

**Citation leads.** GBBS; TeraHAC.

**Decision proposed.** monitor.
