---
id: budiu-2023-dbsp
title: "DBSP: Automatic Incremental View Maintenance for Rich Query Languages"
authors: Mihai Budiu, Tej Chajed, Frank McSherry, Leonid Ryzhyk, Val Tannen (Crossref; arXiv v1 lists four, without Chajed)
year: 2023
venue: PVLDB 16(7) 2023; extended in VLDB Journal 2025
doi: 10.14778/3587136.3587137 (journal: 10.1007/s00778-025-00922-y)
arxiv: 2203.16684
record: crossref:10.14778/3587136.3587137; arxiv:2203.16684 (v1 read)
fulltext: https://arxiv.org/pdf/2203.16684
local: /home/tux/graphlab/papers/r9-dynamic/2023-budiu-dbsp.pdf sha256:ceb677b7e611ea774106554aaa66a1d69dd39e061897f5a6e1cefe4bda2de7ce
code: https://github.com/feldera/feldera [licence not asserted by GitHub, checked through the GitHub API] (successor of the DBSP prototype; not cloned)
read: partial
read_parts: [abstract, §1 overview, §2 streams over abelian groups, integration and differentiation (Def. 2.14–2.19, Theorem 2.22), §3 incremental queries and chain rule, §4 Z-sets intro]
retrieved: 2026-11-30
area: r9-dynamic
cites: [mcsherry-2013-differential]
cited_by: []
---
**Problem and contract.** A small algebra in which any query (relational, aggregation,
recursion) over a database that changes by transactions gets an incremental version
mechanically, with work proportional to the change for linear operators.

**How it works.** Time is "a counter of the sequence of transactions", not wall-clock
time; the database at time t is the integral I of the stream of changes (§1). Values must
form a commutative group (§2, line 318 of our text copy). Collections are Z-sets: maps
from rows to integer weights, so a deletion is a negative weight (§4). The incremental
version of a query Q is Q^Δ = D ∘ Q ∘ I; linear operators are their own incremental
versions; the chain rule (S1 ∘ S2)^Δ = S1^Δ ∘ S2^Δ composes them (§3). Recursion needs
nested time (§5, not read).

**Results, with their conditions.** A formal framework; performance is not the point of
the parts read.

**Limits.** The theory needs a group: floating-point addition is not associative, so
float aggregates are outside its exactness. It maintains views; it does not define
iterative numeric fixed points such as PageRank.

**Takeaways for Everygraph.**
- *Two clocks.* DBSP's time is the batch counter. Everygraph's appended file has the same
  clock (segment number), and separately an event-time column. "As of batch k" (what the
  file held after k appends) and "as of time T" (events with time ≤ T) are different
  questions; m7-05/m9-04 speak only of the second. Reserve the word and the field: the
  manifest's segment number is the version clock; the graph identity after batch k is a
  function of batches 1…k (see synthesis).
- *Exact maintenance needs a group.* Degrees, multiplicities, event counts and integer or
  decimal pair sums are Z-set aggregates: they update exactly under appends and also under
  retractions (negative weights). This is the formal reason behind ADR 0028 S1 ("no
  appends to float sums"). Keep S1.
- *Retractions as negative weights* fit the reserved retraction runs: a retraction is an
  event with weight −1 for its pair, so multiplicity stays exact. Write this into the
  retraction reservation of m9-04 (text only).

**Safe claims and do-not-claim.** Safe: "Incremental view maintenance is exact and
mechanical for operators over commutative groups (DBSP §2–3)." Do not claim that DBSP
covers floating-point aggregates or iterative graph kernels.

**Citation leads.** Differential Dataflow (McSherry et al., CIDR 2013); Naiad (SOSP
2013); Feldera; incremental Datalog (DRed, counting algorithm); Graphsurge (DD-based
views).

**Decision proposed.** adopt as the conceptual model for appends and retractions
(text in the m9-04 design note); no code.
