---
id: traag-2023-flpa
title: Large network community detection by fast label propagation
authors: Vincent A. Traag, Lovro Šubelj
year: 2023
venue: Scientific Reports 13:2701
doi: 10.1038/s41598-023-29610-z
fulltext: https://www.nature.com/articles/s41598-023-29610-z.pdf
local: /home/tux/graphlab/papers/r3-communities/2023-traag-flpa.pdf sha256:da7f79cbe958d456d14c2817ddd420fbdcb02f54fe672d0be7c133ba646865ad
code: igraph (C), branch flpa (not read)
read: full
read_parts: [whole paper: algorithms 1–3, proof of maximality, theoretical graphs (Table 1), synthetic and empirical results (Figs. 1–5, Table 2), Methods]
retrieved: 2026-11-30
record: openalex (citegraph, both seed files)
cites: [traag-2019-leiden]
cited_by: []
area: r3-communities
---
**Problem and contract.** A faster label propagation with the same guarantee: at the end every node's label is a most frequent label among its neighbours.

**How it works.** A FIFO queue of nodes; when a node changes label, neighbours with a different label not yet queued are appended (the same trick as Leiden's fast local move). Sequential, asynchronous.

**Results, with their conditions.** 30–700× faster than igraph LPA and 4–16× faster than the retention variant on 7 graphs (Table 2; 2,000 runs each; Intel E5-2697): LiveJournal 74 s, us-patents 38 s vs 7.4 h. But the partitions are coarse on social graphs: the largest FLPA cluster holds **65.5% of LiveJournal**, 51.8% of twitter-sample, 24.3% of bitcoin; on roadNet-CA no cluster above 0.0%. Fitted scaling exponents 1.21–1.64 in m on synthetic graphs. Leiden (modularity) finds an order of magnitude fewer clusters than LPA and varies more between runs.

**Limits.** Sequential only; order-dependent (the queue); no determinism or parallel claim; quality judged by NMI on 5 tiny social graphs.

**Takeaways for Everygraph.** For m4-09 (LPA/CDLP as a fast preview): plain plurality LPA collapses into a giant cluster on social graphs (65% of lj), so it is a poor map preview; a size-constrained LPA (KaMinPar, akhremtsev-2014) or one Leiden level is safer [I]. The queue (active-node) trick is the same as Leiden's and as our deterministic "active set"; in a deterministic schedule the queue must be replaced by per-round active sets sorted by id (gottesburen-2022 §3.4) [I].

**Safe claims and do-not-claim.** Safe: "FLPA ran 30–700× faster than igraph LPA on 7 graphs up to 69 M edges, with a 65% giant cluster on LiveJournal". Do not claim FLPA is parallel or deterministic.

**Citation leads.** Raghavan 2007 (LPA, pending); Barber & Clark 2009 (LPA as modularity-like objective); Xie & Szymanski (LabelRank).

**Decision proposed.** monitor; for m4-09 prefer size-constrained or deterministic synchronous LPA over plain FLPA.
