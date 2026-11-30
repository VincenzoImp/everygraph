---
id: sacco-1986-buffer
title: Buffer management in relational database systems
authors: Giovanni Maria Sacco, Mario Schkolnick
year: 1986
venue: ACM Transactions on Database Systems 11(4):473–498
doi: 10.1145/7239.7336
record: crossref:10.1145/7239.7336
fulltext: owner download (ACM), 2026-11-30
local: /home/tux/graphlab/papers/r1-ooc/1986-sacco-buffer.pdf sha256:70d6ea56f8223ddafab208fd0d2e54a3972e1cd8e54a095ce5aac1fdc66a5c1c
code: none
read: full
read_parts: [§1–8, Tables I–III, Figs. 1–8 text]
retrieved: 2026-12-01
area: r1-ooc
cites: []
cited_by: []
---
The full journal form of the hot-set model; r11 carded the 1982 VLDB paper
(`r11-architecture/cards/sacco-1982-hotset.md`) and lists this one in its `missing.md`.

**Problem and contract.** Give each query the buffer it needs, known before it runs, so the
optimizer can cost plans by buffer size and the scheduler can avoid thrashing.

**How it works.** The fault count as a function of buffer size is a step curve: stable
intervals separated by a few jumps (§3). A hot point is the lower end of a stable interval;
any size inside an interval costs memory with no fewer faults. Looping reuse gives a sharp
jump at loop size + 1 under LRU (nested scan: faults P1 + P2 above 1 + P2, K1·(1 + P2) below);
index reuse gives a smooth one, interpolated between a cold and a hot point (§3.2–3.4). The
hot set is the chosen hot point: the largest under the buffer (§4.1), or better the one with
the smallest buffer consumption = size × response time, or a weighted sum of faults and
consumption (§4.2.2). Buffer manager (§4.2.1): one LRU chain per query capped at its hot set,
plus a shared free list; a "deficient" query below its hot set may not steal from others.

**Results, with their conditions.** Simulation of System R with 9 queries, buffers of 15 and
19 frames, 4–5 users, times in timerons (Table III). Experiment 1: 30,242 faults against
54,331 for global LRU (0.56×), throughput 1.16×, response 0.66×. Experiment 2: faults 0.83×,
throughput 1.07×, but worst-case unresponsiveness 6.87× worse (small queries queued).
Plan choice (§5): for R1 (20 pages, 5,000 tuples) ⋈ R2 (10 pages, 600 tuples) by nested
scans, the classic I/O cost picks R2 outer (6,010 against 50,200 page reads); with a buffer of
at least 11 frames R1 outer is better, and in [11, 20] the classic choice causes 5,980 more
faults. Fault curves of plans cross.

**Limits.** 1986 database sizes (buffers under 80 KB); a simulation that ignores CPU–I/O
overlap; hot points are an LRU artefact (Chou–DeWitt, r11).

**Takeaways for Everygraph.** It supports two existing rules and adds no new one. (1) Our
planner's grant for a cyclic scan (PageRank passes over a store larger than RAM) should be at
a step of the fault curve: either the whole loop fits or the minimum; memory in between buys
nothing under LRU (r11 T4 "no memory where a holder's curve is flat"; r1 § 3 partial
residency). (2) Plan and grant are chosen together, because plan costs cross as the grant
changes (§5); our planner already costs plans per budget. The space × time "buffer
consumption" matters only with concurrent queries, which 0.1 does not have.

**Safe claims and do-not-claim.** Safe: under LRU, a looping reference set one page larger
than the buffer faults on every reference, and plan costs computed without the buffer size
can pick the wrong join order (§3.2, §5 example). Do not claim: the simulation ratios as
measurements of a real system.

**Citation leads.** Chou–DeWitt DBMIN (r11, carded); Effelsberg–Härder buffer survey (TODS
1984); Denning working-set model.

**Decision proposed.** adopt the principle (already in r11 T4); no new issue. r11 can mark
its `missing.md` row as found and cite this card.
