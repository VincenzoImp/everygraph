---
id: ioannidis-1992-pqo
title: Parametric Query Optimization
authors: Yannis E. Ioannidis, Raymond T. Ng, Kyuseok Shim, Timos K. Sellis
year: 1992
venue: VLDB 1992, pp. 103–114 (journal version VLDB J. 6(2), 1997, doi 10.1007/s007780050037)
doi: none for the conference version
record: Semantic Scholar 0685db30b47d0b389fdebcc9fbc0097894abb52a
fulltext: https://www.vldb.org/conf/1992/P103.PDF
local: /home/tux/graphlab/papers/r11-architecture/1992-ioannidis-parametric-qo.pdf sha256:c8713911209ed030b2d4355e5a967c24dff777753175fea14132d8056b1003da
read: partial
read_parts: [abstract, §1, §3 with Fig. 1, §4.1–4.2, §7]
cites: []
cited_by: [hulgeri-2002-pqo, hulgeri-2003-anipqo]
retrieved: 2026-11-30
area: r11-architecture
---
Read by a helper agent of this area. **Problem.** The buffer size is unknown when the plan is made: produce plans that
are each optimal over a range of buffer sizes, pick one at run time. **Result.** Fig. 1
(ten 20-join queries, 2 to 150 buffer pages): a plan optimal at one buffer size degrades
"significantly" away from it. **For Everygraph:** the budget is our parameter, and our plan
space is tiny, so a plan diagram along the budget axis is a scan of a closed-form model;
no randomized search is needed. **Decision proposed.** adopt a one-dimensional plan
diagram over the budget (shown by `explain`).
