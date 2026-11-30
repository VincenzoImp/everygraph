---
id: mehrotra-2024-graphbenchsok
title: "SoK: The Faults in our Graph Benchmarks"
authors: Puneet Mehrotra, Vaastav Anand, Daniel Margo, Milad Rezaei Hajidehi, Margo Seltzer
year: 2024
venue: arXiv preprint (cs.DB), v1 2024-03-31
arxiv: 2404.00766
record: openalex:W4393905636; arxiv:2404.00766; s2:d178c42b4b4f1aec8a2e3a229ddcc64581fce1ba (no published version found)
fulltext: https://arxiv.org/pdf/2404.00766
local: /home/tux/graphlab/papers/r5-storage/2024-mehrotra-graphbenchsok.pdf sha256:f0934b56aa26181ce85b64884fc6b5796113831e0c2459552209f3123df72ad2
read: partial
read_parts: [abstract, §3.1 (vertex orderings, Figs. 6–7 captions), §3.1.2 with Table 4, §3.2.1 start, recommendations (§ "Vertex Orderings")]
retrieved: 2026-11-30
area: r5-storage
cites: [balaji-2018-reordering, boldi-2004-webgraph]
cited_by: []
---
**Problem and contract.** How dataset properties, including the vertex order, distort graph
system benchmarks. Snowball from Balaji 2018 (cites it as [56]).

**How it works.** Same graph in three orders: default (as shipped), ascending degree,
descending degree. PageRank and CC on Galois, Gemini, GraphChi, Ligra; total user time
across threads; warm cache; 25 runs per case (§3.1.1).

**Results, with their conditions.** Degree order is ~40% faster than the default order for
PageRank on Twitter-2010; the best order differs across systems for citPatents and
soc-LiveJournal (§3.1.1, Fig. 6). Triangle counts change with the vertex order on Ligra for
directed graphs, because its "trust triangle" rule compares ids (§3.1.2, Table 4:
soc-LiveJournal ground truth 946,400,853 trust triangles; Ligra 187,551,052). Advice: report
the order; test default, degree and reverse degree.

**Limits.** Machine and thread counts not read; degree orders only; no reorder cost; no
compression.

**Takeaways for Everygraph.** (1) A metamorphic test: every kernel's answer, relabelled, must
be the same under a random permutation of ids; m1-09 already checks BFS, WCC and PageRank
this way, and triangles should be added (`m3-16-metamorphic-oracle`). (2) Benchmarks should
state the stored order and include the input order and one degree order. Cost: tests only;
no product risk.

**Safe claims and do-not-claim.** Citable, with conditions (warm cache, 25
runs): degree order made PageRank on Twitter-2010 about 40% faster than the default order,
and the best order differs between systems (§3.1.1, Fig. 6); Ligra's trust-triangle count
on soc-LiveJournal changes with the order, 187,551,052 against 946,400,853 (Table 4). Do not
claim: machine or thread details (not read), or any reordering cost.

**Citation leads.** Anand et al., "Smooth Kronecker", GRADES-NDA
2020 (10.1145/3398682.3399161), same group, synthetic-graph benchmarks. No published version
of the SoK found.

**Decision proposed.** adopt (as a test and reporting rule for m3-16 and the bench specs).
