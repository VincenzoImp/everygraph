---
id: bender-2016-antipersistence
title: "Anti-Persistence on Persistent Storage: History-Independent Sparse Tables and Dictionaries"
authors: Michael A. Bender, Jonathan W. Berry, Rob Johnson, Thomas M. Kroeger, Samuel McCauley, Cynthia A. Phillips, Bertrand Simon, Shikha Singh, David Zage
year: 2016
venue: PODS 2016
doi: 10.1145/2902251.2902276
record: crossref:10.1145/2902251.2902276; unpaywall → OSTI 1365241
fulltext: https://www.osti.gov/servlets/purl/1365241
local: /home/tux/graphlab/papers/r9-dynamic/2016-bender-antipersistence.pdf sha256:f580177957d433e3f3fafe992f2f273bd3beba7807cb181a6fd38917cb09fb71
code: none checked
read: partial
read_parts: [abstract, §1]
retrieved: 2026-11-30
area: r9-dynamic
cites: [naor-2001-antipersistence]
cited_by: []
---
**Problem and contract.** History-independent external-memory structures: a packed-memory
array, a cache-oblivious B-tree and an external-memory skip list whose on-disk bits
reveal only their content.

**How it works.** A history-independent PMA (randomized rebalancing whose layout depends
only on the set and random bits), used to build the B-tree; amortized O(log² N) element
moves per update w.h.p. (abstract).

**Results, with their conditions.** Simple experiments suggest the practical cost of
history independence over a normal PMA is "not too large" (abstract).

**Limits.** Randomized; small experiments.

**Takeaways for Everygraph.** History independence on storage is achievable even for
mutable structures, at a moderate cost; Everygraph gets it for free because its runs are
immutable and canonically encoded. Evidence only.

**Safe claims and do-not-claim.** Safe: "History-independent PMAs and B-trees exist for
external memory (PODS 2016)." No numbers.

**Citation leads.** Naor & Teague; history-independent dynamic partitioning (PACMMOD
2024).

**Decision proposed.** monitor.
