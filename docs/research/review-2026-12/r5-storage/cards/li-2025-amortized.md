---
id: li-2025-amortized
title: "Amortized Cost in Graph Reordering: Why BFS Ordering Deserves More Attention"
authors: Shang-Lin Li, Tung-Wei Kuo
year: 2025
venue: SSDBM 2025 (article 2, 12 pages)
doi: 10.1145/3733723.3733730
record: openalex:W4411469363; crossref:10.1145/3733723.3733730
fulltext: none read. Open access (CC BY per Semantic Scholar; Unpaywall is_oa=true) at https://dl.acm.org/doi/pdf/10.1145/3733723.3733730, but the ACM site answers 403 to curl and WebFetch (anti-bot wall; not bypassed). No arXiv, no author copy, no Wayback snapshot.
local: none
read: inaccessible
read_parts: [abstract and search snippets only]
retrieved: 2026-11-30
area: r5-storage
cites: [balaji-2018-reordering]
cited_by: []
---
**Problem and contract.** Amortized cost of a reorder = the number of kernel runs needed to
pay back the reordering time; negative when the order brings no gain (abstract).

**How it works.** Not read. Compared: BFS order, Gorder, RCM, degree-based orders (abstract).

**Results, with their conditions.** Abstract only: BFS order has the lowest amortized cost in
47 of 60 test cases; on "bi-fkr" it is 90% lower than the others; on Barabási–Albert graphs
the cost of all orders rises with m; on PC graphs BFS's falls with p. Baseline order,
machine, threads and kernels: not known.

**Limits.** Nothing checked at the primary source.

**Takeaways for Everygraph.** If the tables confirm it, it supports m1-09's finding that a
sequential BFS order is cheap (0.9–25 s on lj to twitter-sym at 16 threads, exploratory) and
the fastest for BFS (0.31–0.64). It would also give the break-even metric a name for
`explain()`. Decision blocked: whether BFS order should be the cheap fallback compaction
order before BP.

**Safe claims and do-not-claim.** Citable only as the abstract's claim: BFS order has
the lowest amortized reordering cost in 47 of 60 test cases. Do not claim: the machine,
baseline, kernels or any table, nor that it confirms m1-09; the full text was not read.

**Citation leads.** Full text: ACM open access copy (owner, from a
browser). RCM (Cuthill–McKee) as a baseline order.

**Decision proposed.** monitor; the owner can fetch the PDF from a browser (CC BY).
