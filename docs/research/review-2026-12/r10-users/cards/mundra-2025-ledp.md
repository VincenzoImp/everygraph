---
id: mundra-2025-ledp
title: Practical and accurate local edge differentially private graph algorithms
authors: Pranay Mundra, Charalampos Papamanthou, Julian Shun, Quanquan C. Liu
year: 2025
venue: PVLDB 18(11):4199–4213
doi: 10.14778/3749646.3749687
record: crossref:10.14778/3749646.3749687
fulltext: https://vldb.org/pvldb/vol18/p4199-mundra.pdf
local: /home/tux/graphlab/papers/human-factors/2025-mundra-ledp-graph-algorithms.pdf sha256:e777ed10c22c9a6a3ec2c7d506a93bfd00189e15a68ca0ea9c0bfa21a40b7b0d
read: abstract
read_parts: [abstract, Fig. 1, start of §1]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
---
Local edge-DP (each node privatises its own adjacency; the curator is untrusted) for k-core
decomposition and triangle counting; abstract reports k-core errors within 3x of exact against
131x for a prior baseline, triangle-count error reduced by up to six orders of magnitude. **For
Everygraph:** wrong trust model — the analyst holds the whole graph and is the curator; local DP
only matters if graphs are ever collected from users (not planned). Decision: reject for m9-12;
keep as a pointer if a crowdsourced-graph use appears.

**Safe claims and do-not-claim.** Safe: "local edge-DP assumes an untrusted curator". Do not cite its error figures: read from the abstract only.

**Citation leads.** None needed for Everygraph.

**Decision proposed.** reject (wrong trust model).
