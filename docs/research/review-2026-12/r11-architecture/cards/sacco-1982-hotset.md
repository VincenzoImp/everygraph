---
id: sacco-1982-hotset
title: A Mechanism for Managing the Buffer Pool in a Relational Database System Using the Hot Set Model
authors: Giovanni Maria Sacco, Mario Schkolnick
year: 1982
venue: VLDB 1982, pp. 257–262
doi: none
record: none from APIs (Crossref returns only the TODS 1986 follow-up, 10.1145/7239.7336)
fulltext: https://www.vldb.org/conf/1982/P257.PDF
local: /home/tux/graphlab/papers/r11-architecture/1982-sacco-hotset.pdf sha256:6c9b6f82b0b70f47f879710fe5c37e67c31e764e0506ed2fc0d2fd3182f73bc8
read: partial
read_parts: [§1, §2, §3 mechanism, Figs. 1–4 as described in the text]
retrieved: 2026-11-30
area: r11-architecture
cites: []
cited_by: [chou-1985-dbmin, oneil-1993-lruk]
---
Read by a helper agent of this area.

**Problem and contract.** Under LRU, a process that cycles through more pages than the
buffer holds faults on every reference ("internal thrashing").

**How it works.** The optimizer predicts a hot set size, the largest "hot point" (a jump
in faults against buffer size) below the available buffer; each process gets its own LRU
chain capped at it.

**Results, with their conditions.** Figures 1–3 (System R queries, 20-page buffer) show
faults jumping at hot points. Figure 4 shows the best join order changing with the
buffer size (5,000 against 44,000 units for one plan below 10 frames).

**Limits.** The hot points are an artefact of LRU (Chou and DeWitt's critique).

**Takeaways for Everygraph.** LRU over a cyclic scan gives exactly the cliff the owner
wants to avoid: no hits until the whole loop fits. The plan and its memory grant must be
chosen together.

**Safe claims and do-not-claim.** Safe: "plan cost depends on the memory grant; an LRU
cyclic set larger than the buffer faults on every reference." Do not quote throughput
numbers (not read).

**Citation leads.** Sacco and Schkolnick, TODS 1986 (missing.md).

**Decision proposed.** adopt the principle (choose plan and grant together).
