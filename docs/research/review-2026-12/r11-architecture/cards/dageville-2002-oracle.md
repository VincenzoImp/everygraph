---
id: dageville-2002-oracle
title: SQL Memory Management in Oracle9i
authors: Benoît Dageville, Mohamed Zaït
year: 2002
venue: VLDB 2002, pp. 962–973
doi: 10.1016/B978-155860869-6/50095-0
record: Semantic Scholar 357f10dce47c812d5c16a0e517b1ee85c5a05c80
fulltext: https://www.vldb.org/conf/2002/S29P03.pdf
local: /home/tux/graphlab/papers/r11-architecture/2002-dageville-oracle9i-sql-memory.pdf sha256:74b7af8be50413518856210cb7b65fa44910301183da8c0f3c50ca6e4b1a572f
read: full
read_parts: [§1–§7, Figs. 1, 2, 5–13, Eqs. 1–2]
cites: [pang-1993-sort]
cited_by: []
retrieved: 2026-11-30
area: r11-architecture
---
Read by a helper agent of this area. The coordinator of the area checked the one-pass and cache thresholds (§1–2)
and the 5% cap in the text copy.

**Problem and contract.** The administrator sets one global target for the memory of all
sort and hash work areas. The system sizes every work area so that the total stays near
the target, for a workload that is unknown and changes.

**How it works.**
- Each work area publishes a profile: minimum, one-pass and cache (fully in memory)
  sizes, and its degree of parallelism.
- A daemon recomputes, every 3 s, a bound B: the largest value whose expected sizes,
  summed over all profiles, stay within the target (§4.2.2, Eq. 1).
- Expected size (§4.2.1): never below the minimum, never above the cache size, otherwise
  B; but a sort gets only its one-pass size between one-pass and cache, because a sort
  gains nothing there. Times the degree of parallelism; capped at 5% of the target
  (serial) or 30% (parallel).
- When usage drifts more than ±10% from the target, a running query recomputes the
  bound itself (§4.3). Operators adapt their memory while they run (§4.4).
- An advisor replays the workload history at fractions and multiples of the target and
  shows the administrator a curve of "cache hit %" against target (§5, Fig. 9).

**Results, with their conditions.**
- Figs. 1–2: a sort's time is flat from one-pass to cache, then drops at the cache point:
  a cliff by design. A hash join's time falls in steps between one-pass and cache, one
  step per partition kept in memory.
- Figs. 10–11 (SUN E4000, 2 GB RAM, TPC-H 30 GB, a Q9 variant at parallelism 10): with
  one user, manual 5 MB work areas 51 min, manual 15 MB 26 min, automatic (1.5 GB target)
  11 min; manual 15 MB pages from 6 users; automatic stays on target.
- Fig. 13 (10 hours, 10 GB target): allocation never exceeds the target by more than
  5.5%.
- Fig. 9: a knee near 500 MB; at 3 GB, one more GB adds about 2 points of hit rate.

**Limits.** The study is "not comprehensive" (the authors). The bound algorithm is not
given in detail. Multi-user setting.

**Takeaways for Everygraph.**
- The profile (minimum, partial, full, and the benefit curve between) is the declaration
  § 2.5 of the synthesis asks of each holder. Rule 3 generalizes: give no memory where a
  holder's curve is flat; give it to a holder whose curve slopes.
- The advisor curve is the explainable plan: evaluate the closed-form model at several
  budgets and print time against budget, so the user sees the next cliff.
- Figs. 1–2 name the cause of cliffs: an operator with a flat middle. The cure is an
  operator whose curve slopes, as a resident fraction does (O1).
- Test: E1 and E2 of the synthesis.

**Safe claims and do-not-claim.** Safe: "Oracle9i sizes work areas from one global target,
with a bound recomputed periodically and per-operator minimum, one-pass and cache
thresholds; it showed administrators a curve of hit rate against target." Do not claim the
bound algorithm is published or that adaptation overheads were measured.

**Citation leads.** Oracle 11g automatic memory management; SQL Server memory grants and
grant feedback.

**Decision proposed.** adopt the holder profiles, the division rule and the advisor curve.
