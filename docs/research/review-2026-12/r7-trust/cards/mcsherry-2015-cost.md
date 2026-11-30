---
id: mcsherry-2015-cost
title: "Scalability! But at what COST?"
authors: Frank McSherry, Michael Isard, Derek G. Murray
year: 2015
venue: HotOS XV (USENIX)
record: s2:d133ef683d10af9102dad8a2a974b388fa42526a (DBLP conf/hotos/McSherryIM15)
fulltext: https://www.usenix.org/system/files/conference/hotos15/hotos15-paper-mcsherry.pdf
local: /home/tux/graphlab/papers/measurement/2015-mcsherry-cost.pdf sha256:8a818ed9f06ee1a735974d7772d57737e7839657d1b38c0030151f11fb3b8eda
code: https://github.com/frankmcsherry/COST (MIT; not re-read here; built under bench/ by PR #250)
read: full
read_parts: [§1–5 (short paper), Fig. 2–6]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: [mehrotra-2024-sok]
---
**Problem and contract.** Scalability numbers hide inefficiency. COST (Configuration
that Outperforms a Single Thread) is the hardware a parallel system needs before it beats
a competent single-threaded implementation of the same task.

**How it works.** Single-threaded Rust implementations of PageRank and connectivity
(label propagation; union-find with weighted union) over the same graphs as published
systems, on a 2014 laptop, data from SSD (vertex order or Hilbert order).

**Results, with their conditions.** Connectivity on twitter_rv: union-find from SSD 15 s
(Fig. 4, one thread), faster than published 128–512-core runs; GraphLab reported 3.6 s on
512 cores, COST 512; GraphX has unbounded COST (no configuration beat one thread) (§ 3–4).
Edge order matters for one thread too (vertex vs Hilbert order).

**Limits.** 2015 systems, distributed platforms; a short opinion paper with simple
experiments.

**Takeaways for Everygraph.** Already adopted: the COST line in m3-12 (S9) and m8-03 rule
6; the COST code is built under `bench/` (PR #250). For us COST also has a budget form:
the smallest *memory budget* at which our out-of-core run beats a one-thread in-RAM run
of the COST code. Report it beside the thread COST in the capacity curve. Cost: one more
column. Licence: MIT, kept under `bench/` only.

**Safe claims and do-not-claim.** Safe: "a single thread on a laptop beat several
distributed graph systems in 2015." Do not imply modern single-machine systems have high
COST without measuring them.

**Citation leads.** Graphalytics; GAP; "A Distributed Graph Processing Benchmark"? (not
chased); McSherry's blog follow-ups.

**Decision proposed.** adopt (already planned); add the budget form of COST.
