---
id: mcsherry-2015-cost
title: "Scalability! But at what COST?"
authors: Frank McSherry, Michael Isard, Derek G. Murray
year: 2015
venue: HotOS XV, 2015
doi: none
record: publisher page https://www.usenix.org/system/files/conference/hotos15/hotos15-paper-mcsherry.pdf (title page read; the DBLP API did not answer on 2026-11-30)
fulltext: https://www.usenix.org/system/files/conference/hotos15/hotos15-paper-mcsherry.pdf
local: /home/tux/graphlab/papers/r8-scale/2015-mcsherry-cost.pdf sha256:8a818ed9f06ee1a735974d7772d57737e7839657d1b38c0030151f11fb3b8eda
code: https://github.com/frankmcsherry/COST
read: full
read_parts: [§1–6, Tables 1–5]
retrieved: 2026-11-30
area: r8-scale
cites: []
cited_by: []
---
**Problem and contract.** COST: the configuration that outperforms a single thread. A
metric that charges a scalable system for its overheads.

**Results, with their conditions.** Table 2: 20 PageRank iterations on twitter_rv and
uk-2007-05: published systems on 16–128 cores took 249–3,160 s (twitter) and 462–6,972 s
(uk-2007-05); a single thread on a 2014 laptop took 300 s from SSD and 275 s from RAM
(twitter) and 651 s from SSD (uk-2007-05). Hilbert-ordered edges and union-find made the
single thread faster still in later tables.

**Limits.** Old systems; laptop vs cluster times on different hardware (the authors state
it as an upper bound on the systems' advantage).

**Takeaways for Everygraph.** *Every server-scale claim (m9-13) must report the
single-thread time of the same code and the self-relative speedup, and compare with the
best single-thread baseline.* Parallel efficiency at 64–128 cores only counts beside the
1-thread time. Where: m9-13 acceptance, m8-03 public benchmarks.

**Safe claims and do-not-claim.** Safe: the COST definition and Table 2 as reported. Do
not reuse their times.

**Citation leads.** The COST repository; Gill 2020 and GBBS 2018 (single machine beats
clusters).

**Decision proposed.** adopt (as a reporting rule for m9-13).
