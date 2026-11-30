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
read: full
read_parts: [all sections §1–§10 of the PVLDB paper; technical-report appendices not read]
retrieved: 2026-11-30
full_read: 2026-11-30 (continuation round)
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

**Full read (2026-11-30, continuation round).** The parts not read before (§ 4.2–§ 4.4, § 5 recursion, § 6
incremental recursive programs and their complexity, § 7 aggregation, grouping,
antijoin, streaming windows and while loops, § 8 implementation, § 9 related work, § 10)
were read now; the appendices of the technical report were not. New points:
(1) *Linearity of SUM assumes exact arithmetic.* SUM is "a linear transformation between
the group Z[A] and the result group (Z, and R respectively)" (§ 7.2); IEEE floating-point
addition is not associative, so it is not a group in practice. DBSP's guarantee that an
incremental SUM equals the recomputed one therefore holds for integers and exact
decimals, not for floats. This is the precise reason behind ADR 0028 S1 (no appends to
float pair sums), now stated from the source. (2) *MIN is not incremental under
deletions*: it is computed "by brute force" with work proportional to the whole
relation (§ 7.2). So a min-label WCC is cheap to maintain under insertions only;
retractions (R6) need per-component state or recomputation. (3) *Recursive queries keep
per-iteration state*: an incremental recursive query does as many fixed-point iterations
as the batch one in the worst case, and its memory grows with the number of iterations,
because it caches the changes of every earlier iteration (§ 6.2), the same cost class as
GraphBolt's per-iteration state. (4) *Time.* DBSP inputs arrive in logical time order;
unlike Differential Dataflow, past values cannot be updated (§ 9); windows are defined on
physical timestamps carried in the data and use bounded memory only when the clock θ is
monotone (§ 7.6.1). Both points support R5: the transaction clock and the event-time
column are distinct, and out-of-order event times break the bounded-window argument.
Takeaways stand; the S1 argument is sharpened.

**Decision proposed.** adopt as the conceptual model for appends and retractions
(text in the m9-04 design note); no code.
