---
id: markl-2004-pop
title: Robust Query Processing through Progressive Optimization
authors: Volker Markl, Vijayshankar Raman, David Simmen, Guy Lohman, Hamid Pirahesh, Miso Cilimdzic
year: 2004
venue: SIGMOD 2004, pp. 659–670
doi: 10.1145/1007568.1007642
record: Crossref 10.1145/1007568.1007642
fulltext: owner download (2026-11-30)
local: /home/tux/graphlab/papers/r11-architecture/2004-markl-pop.pdf sha256:cfb85aab11a80e5aafb18ee64261432833468b13f90d686e96ad84e58a3f2116
read: full
read_parts: [§1–§8, Figs. 1–16, Table 1]
cites: [avnur-2000-eddies, hulgeri-2002-pqo]
cited_by: [raman-2004-pop]
retrieved: 2026-11-30
area: r11-architecture
---
The main paper behind the demonstration `raman-2004-pop`.

**Problem and contract.** A plan chosen from wrong cardinality estimates can be orders of
magnitude slow. POP checks estimates during execution and re-optimizes when a plan is
proven suboptimal, reusing the work done.

**How it works.**
- *Validity range* (§2.2): when the optimizer prunes plan P_alt in favour of P_opt with
  the same properties, it finds the input cardinality where their cost curves cross and
  narrows the range of each input edge. Real cost functions are thousands of lines, not
  smooth and not piecewise linear, so the crossing is found numerically: a modified
  Newton–Raphson, capped at 3 iterations, conservative (it never reports a false
  suboptimality; Fig. 5). Ranges are only against *structurally equivalent* plans (same
  edges: other join methods, swapped inputs), not other join orders, to avoid guesses
  about unseen correlations (theorem in §2.2).
- *CHECK operators* (§3, Table 1): lazy checks above materialization points (SORT, TEMP,
  hash-join build: no rework, results reused); lazy checks with an added materialization
  on the outer of a nested-loops join; eager checks (buffered, without compensation, with
  deferred compensation by an anti-join). Default: only the two lazy kinds; eager kinds
  are off because they may throw away arbitrary work.
- Partial results become temporary materialized views; the optimizer chooses by cost
  whether to reuse them, because a wrong join order may have built a huge result that is
  cheaper to discard (§2.3).
- At most 3 re-optimizations per query (§7).
- CHECK can watch other quantities than cardinality: "memory consumption, execution time,
  or even the overall system load" (§8).

**Results, with their conditions.** DB2 prototype.
- TPC-H Q10 with a parameter marker (Power3 375 MHz, 3 GB): POP stays within 2× of the
  plan chosen with correct estimates over all selectivities, and up to about 4× faster
  than the plan without POP (Fig. 11).
- Overhead of lazy checks with re-optimization: about 2–3% (Fig. 12); of added
  materializations on nested-loops outers: under 3% (Fig. 13).
- Real workload (department of motor vehicles, 39 queries, 7.4 GB, 8-way Power4): 22
  queries faster, **17 slower** ("slight to moderate"); speed-ups up to almost two orders
  of magnitude, worst regression 5× (Figs. 15–16). Causes given: better estimates after
  re-optimization picked a worse plan because two errors had cancelled before, and an
  over-eager cost model for reuse. The longest query fell from over 20 to under 5 minutes.

**Limits.** Cardinality only in the prototype; validity ranges miss crossings with other
join orders; counters need global synchronization on parallel systems (§7).

**Takeaways for Everygraph.**
- Confirms T11, now on the main paper: a plan's validity range comes from the crossings
  of cost curves. POP needs a numeric root-finder because its costs are not piecewise
  linear; Everygraph's one-parameter, piecewise-linear arms make the crossings exact. This
  is a reason to keep them that way (T11 already says so).
- Qualifies T12. Run-time re-planning has a real regression risk even when each check is
  sound: 17 of 39 real queries got slower, one 5×. So: (a) adapt only at points with no
  rework (POP's lazy checks at materialization points = our pass boundaries, the
  "moments of symmetry" of `avnur-2000-eddies`); (b) cap the number of switches per run
  (POP: 3); (c) switch only when the measured rate is outside the plan's validity range,
  not on any difference; (d) log each switch (T12 already says so). Everygraph's re-plans
  change only physical choices whose results are identical, so the risk is time, never
  bits.
- The "distress" event of T12 (memory near the budget) is the same mechanism as a CHECK
  on memory consumption, which POP names as an extension (§8).

**Safe claims and do-not-claim.** Safe: "POP's lazy checks cost about 2–3%; on 39 real
queries 22 got faster and 17 slower, worst 5× (Markl et al. 2004, Figs. 12, 15–16)." Do
not claim POP results on graph workloads.

**Citation leads.** Kabra–DeWitt 1998; LEO (Stillger et al. 2001); Babu et al.,
proactive re-optimization 2005 (queue, missing); Tukwila (Ives 2002).

**Decision proposed.** adopt validity ranges (T11); adopt the cap and the range test for
T12's switches.
