---
id: raman-2004-pop
title: Progressive Optimization in Action (demonstration of POP)
authors: Vijayshankar Raman, Volker Markl, David Simmen, Guy Lohman, Hamid Pirahesh
year: 2004
venue: VLDB 2004 (demonstration), pp. 1337–1340
doi: none from an API (the main paper is SIGMOD 2004, doi 10.1145/1007568.1007642)
record: Crossref 10.1145/1007568.1007642 (main paper)
fulltext: https://www.vldb.org/conf/2004/DEMP22.PDF
local: /home/tux/graphlab/papers/r11-architecture/2004-raman-pop-demo.pdf sha256:22b4ac1d94ae0dd6765c52294acd1aa464db1e23328e3ae63aae22b42bde99e1
read: full
read_parts: [the 4-page demonstration; the SIGMOD paper is read in full in markl-2004-pop]
cites: [markl-2004-pop]
cited_by: []
retrieved: 2026-11-30
area: r11-architecture
---
Read by a helper agent of this area. When the optimizer prunes one plan in favour of another, it finds the cardinality
where their cost curves cross; these crossings give each plan a validity range. CHECK
operators compare the actual cardinality with the range and trigger re-optimization.
**For Everygraph:** a validity range over the budget ("this plan stays best between a and
b GiB") is cheap for a closed-form, one-parameter model, and `explain` can print it: the
user then sees where the next cliff is. A run-time CHECK on bytes per second or on
iterations can trigger the kohn-2018-adaptive switch. The SIGMOD paper's results are in `markl-2004-pop`
(read in full 2026-11-30), including its 17 regressions out of 39 real queries. **Decision proposed.** adopt budget validity ranges in `explain`.
