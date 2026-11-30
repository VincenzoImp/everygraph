---
id: kohn-2018-adaptive
title: Adaptive Execution of Compiled Queries
authors: André Kohn, Viktor Leis, Thomas Neumann
year: 2018
venue: ICDE 2018, pp. 197–208
doi: 10.1109/ICDE.2018.00027
record: Semantic Scholar a1695c5519ce8080d0300d17a45c53d17d3db616
fulltext: https://db.in.tum.de/~leis/papers/adaptiveexecution.pdf
local: /home/tux/graphlab/papers/r11-architecture/2018-kohn-adaptive-execution.pdf sha256:22c52605219990006a75f88477ccf41103a078776bbfe385e2635d81212dd658
read: partial
read_parts: [§I–§III with Figs. 2–7, headline numbers of §V]
cites: []
cited_by: []
retrieved: 2026-11-30
area: r11-architecture
---
Read by a helper agent of this area.

**Problem and contract.** Choose per pipeline between interpreting, unoptimized and
optimized compiled code, without trusting estimates. A switch loses no work: all modes
"semantically execute the same instructions on the same data structures".

**How it works (§III, Fig. 7).** After each morsel, measure the processing rate, then
extrapolate the remaining time of each option: stay (n / r / w), or pay the compile time c
and continue at r × speedup. Take the minimum. Compile time comes from a near-linear fit
on instruction count; speedups are measured constants.

**Results, with their conditions.** TPC-H SF1, 8-core Ryzen: bytecode 3.6× slower than
unoptimized and 5.0× slower than optimized code (geometric mean); the largest TPC-DS
query compiles in 911 ms. Adaptive execution beats every static mode (§V, headline only).

**Limits.** Morsel order is not deterministic; the paper does not address bit-identity.

**Takeaways for Everygraph.** The template for run-time adaptation: at each pass boundary,
measure the pass time, extrapolate the remaining passes, and switch a physical choice when
"setup + remaining at the new rate" wins. Uses: build the raw copy mid-run (a dynamic
`break_even`), grow the resident fraction when PageRank needs more iterations than
expected. Bits stay the same if the sources hand out the same lists (D14). Test: PageRank
with `max_iter` 50 on a graph planned compressed; a switch at pass 3 against a fixed plan;
identical output, lower time.

**Safe claims and do-not-claim.** Do not claim the paper handles memory budgets.

**Citation leads.** "Permutable compiled queries" (PVLDB 2020).

**Decision proposed.** experiment: pass-boundary extrapolation for the raw copy and the
resident fraction.
