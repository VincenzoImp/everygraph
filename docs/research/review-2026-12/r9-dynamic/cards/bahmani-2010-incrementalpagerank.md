---
id: bahmani-2010-incrementalpagerank
title: "Fast Incremental and Personalized PageRank"
authors: Bahman Bahmani, Abdur Chowdhury, Ashish Goel
year: 2010
venue: PVLDB 4(3) 2010
doi: 10.14778/1929861.1929864
record: crossref:10.14778/1929861.1929864
fulltext: https://www.vldb.org/pvldb/vol4/p173-bahmani.pdf
local: /home/tux/graphlab/papers/r9-dynamic/2010-bahmani-incremental-pagerank.pdf sha256:c9bfdc50743f7930f647b114f6f1d96d7d0fff33c000760b70445e9598913317
code: none
read: partial
read_parts: [abstract, §1, §2 model (random arrival order, Monte Carlo with stored walks), main theorem statements]
retrieved: 2026-11-30
area: r9-dynamic
cites: []
cited_by: []
---
**Problem and contract.** Keep PageRank (and personalized PageRank, SALSA) estimates
current as edges arrive in a social network, in distributed shared memory.

**How it works.** Monte Carlo: store R random walk segments per node; when an edge
arrives, only walks through its source that would now take it are re-simulated. With
adversarially chosen edges arriving in random order and reset probability ε, the expected
total work to keep estimates of every node's PageRank is O(n ln m / ε²) over m arrivals;
naive power-iteration recomputation per edge needs Ω(m² / ln(1/(1−ε))) and naive Monte
Carlo O(mn/ε) (abstract). Deletions are handled as efficiently.

**Results, with their conditions.** Theoretical bounds plus experiments on Twitter-like
data (not read).

**Limits.** Randomized estimates; random-arrival assumption.

**Takeaways for Everygraph.** The classic incremental PageRank is randomized and
approximate; it cannot meet the deterministic contract. Relevant only if Everygraph adds
an explicitly approximate, seeded PageRank family (api-sketch § 2.8 already defines how
approximate results are labelled). Record as "approximate incremental: yes, with seed
and stored walks" in the capability sheet.

**Safe claims and do-not-claim.** Safe: "Monte Carlo PageRank with stored walks updates
in O(n ln m / ε²) total expected work under random edge arrival (Bahmani et al. 2010)."
Do not claim exactness.

**Citation leads.** Zhang, Lofgren, Goel (dynamic PPR, KDD 2016); FAST-PPR.

**Decision proposed.** reject for the default; note for approximate variants.
