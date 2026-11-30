---
id: avnur-2000-eddies
title: "Eddies: Continuously Adaptive Query Processing"
authors: Ron Avnur, Joseph M. Hellerstein
year: 2000
venue: SIGMOD 2000, pp. 261–272
doi: 10.1145/342009.335420
record: Crossref 10.1145/342009.335420
fulltext: owner download (2026-11-30); https://dsf.berkeley.edu/papers/sigmod00-eddy.pdf
local: /home/tux/graphlab/papers/r11-architecture/2000-avnur-eddies.pdf sha256:c0277ee9428fd0f3bb3a49b08e20450c99c21043fb78c1a2e15d8403ad998a19
read: full
read_parts: [§1–§6, Figs. 1–13, Table 1]
cites: []
cited_by: [raman-2004-pop, markl-2004-pop]
retrieved: 2026-11-30
area: r11-architecture
---
**Problem and contract.** Reorder the pipelined operators of one query while it runs,
because costs, selectivities and input rates change during the run (wide-area sources,
correlated predicates, disk zones). The goal is adaptivity, not best-case speed: "we
favor adaptivity over best-case performance" (§2).

**How it works.**
- *Moments of symmetry* (§2.1): points where an operator can swap its inputs without
  changing its state (the end of an inner loop in a nested-loops join; every tuple in a
  pipelined hash join). *Synchronization barriers*: points where one input waits for the
  other. Eddies choose join algorithms with frequent symmetry and few barriers (ripple
  joins); hybrid hash join (blocking) and merge join are excluded (§2.2.3).
- An eddy is an n-ary tuple router between the inputs and the operators. Each tuple carries
  Ready and Done bits; ordering constraints are kept by the Ready bits (§3.2).
- Routing (§4): back-pressure of fixed-size queues alone captures cost but not
  selectivity; a lottery (one ticket per tuple given, one taken back per tuple returned)
  captures both; a window scheme (banked and escrow tickets) forgets old history.

**Results, with their conditions.** One Sun Ultra-1, 160 MB RAM, synthetic tables of
10,000–80,000 tuples, artificial spin-loop costs.
- Static costs and selectivities: the lottery eddy "nearly" matches the best static order
  (Figs. 4, 5, 7, 8); the naive eddy lands between best and worst on selectivity (Fig. 5).
- Changing costs: the windowed eddy beats both static plans (Figs. 10, 11).
- Failure, stated by the authors: with a delayed input the eddy routes most tuples to the
  wrong join and fills its hash table (Figs. 12, 13); "our eddy … does not adapt to
  initial delays … as well as it could".
- The routing is randomized (lottery): two runs can route the same tuple differently.

**Limits.** Single site, in memory, no spill. The pre-optimizer still fixes the spanning
tree and join algorithms. POP's authors note that eddies pay "a big overhead in steady
state" and route greedily per row without the overall cost (`markl-2004-pop` §1.2).

**Takeaways for Everygraph.**
- Rejection for kernels stands, now on the full text: the order of work is chosen per
  tuple by a lottery, which is the opposite of a fixed order of arithmetic (D14).
- The useful idea is the vocabulary. Adapt only at a *moment of symmetry*, where the state
  allows a change without rework. In Everygraph these are pass and phase boundaries: the
  per-node arrays are complete and no reader holds a window. This is the same rule as
  T12 ("only at pass and phase boundaries") and POP's lazy checks at materialization
  points (`markl-2004-pop` §3.1).
- The failure with a delayed input is a warning for any learned routing: a rule that
  learns from recent rates can lock in a bad choice when the rates are transient. Kohn's
  rule extrapolates from a whole measured pass, which is a longer window.

**Safe claims and do-not-claim.** Safe: "Eddies reorder operators per tuple at moments
of symmetry, with a lottery; they matched the best static order in static tests and lost
with a delayed input (Avnur and Hellerstein 2000, Figs. 4–13)." Do not claim any speed-up
outside the synthetic single-site tests.

**Citation leads.** Ripple joins (Haas, Hellerstein 1999); Kabra–DeWitt mid-query
re-optimization (SIGMOD 1998); Query Scrambling; Rdb competition (Antoshenkov 1996);
`markl-2004-pop` (read).

**Decision proposed.** reject for kernels; adopt the "moment of symmetry" wording for
T12's boundaries.
