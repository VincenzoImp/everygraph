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
read: full
read_parts: [§I–§VII, Figs. 1–15, Tables I–II; §IV (the bytecode VM and its register allocation) read for completeness, not used]
cites: [leis-2015-optimizers]
cited_by: []
retrieved: 2026-11-30
area: r11-architecture
---
First read by a helper agent of this area (§I–§III). Read in full by the area on
2026-11-30 (continuation round).

**Problem and contract.** Choose per pipeline between a bytecode interpreter, unoptimized
and optimized machine code, without trusting the optimizer's estimates. A switch loses no
work: all modes "semantically execute the same instructions on the same data structures",
and the VM "must behave 100% identical to native machine code" (§III, §IV).

**How it works (§III).**
- Work is cut into morsels. A handle per worker function holds every compiled variant; the
  dispatch code picks the fastest variant available for each morsel (Fig. 5). Switching is
  a pointer change.
- One worker thread re-evaluates after every morsel, starting 1 ms into the pipeline.
  It averages the measured tuple rates of all threads and extrapolates the remaining time
  of each option (Fig. 7):
  `t0 = n / r0 / w`;
  `t1 = c1 + max(n − (w−1)·r0·c1, 0) / r1 / w` (the other threads keep working while one
  compiles). It takes the minimum.
- Compile time comes from a near-linear fit on instruction count (Fig. 6); speed-ups are
  measured constants. "Adaptive execution only requires rough extrapolations."
- The remaining work n is always known, because the size of the scanned relation or hash
  table is recorded when the pipeline starts.

**Results, with their conditions.** HyPer, 8-core Ryzen 7 1700X, 32 GB:
- TPC-H, all 22 queries, SF 0.01 to 30, 8 threads (Fig. 13): adaptive execution matches
  the best static mode at every scale factor (it never compiles at SF 0.01–0.1) and beats
  both compiled modes at SF 30.
- TPC-H Q11, SF 1, 4 threads (Fig. 14): 10%, 40% and 80% faster than unoptimized
  compilation, bytecode and optimized compilation; it compiles 2 of the 7 pipelines.
- Bytecode is 3.6× slower than unoptimized and 5.0× slower than optimized code
  (geometric mean, Table II).
- Very large generated queries (Fig. 15): optimized compilation passes 4 s at 10,000
  instructions; bytecode runs the largest query in 0.9 s.

**Limits.** Morsel order is not deterministic; the paper does not address bit-identity.
The decision uses measured rates, so it needs a first slice of work before it can act.
The constants (speed-ups, compile-time fit) come from TPC-H and TPC-DS only.

**Takeaways for Everygraph.**
- The template for run-time adaptation: at each pass boundary, measure the pass time,
  extrapolate the remaining passes, and switch a physical choice when "setup + remaining
  at the new rate" wins. Uses: build the raw copy mid-run (a dynamic `break_even`); grow
  the resident fraction once the first pass shows the drive is the limit (r1-ooc's f*).
  Bits stay the same because every source hands out the same lists (D14).
- It reduces how much the plan-time model must be right: the first pass measures the rate
  that `cost.rs` guesses (6× off in memory on Friendster, synthesis § 2.3). "Rough
  extrapolations" are enough when the options differ by large factors.
- Where: `run.rs` (pass loop), the monitor of #296, provenance (#295). Cost: small once
  the source can change between passes (synthesis § 2.7 mechanism gaps). Licence: idea
  only. Alternative: plan-time choice only (today). Test: PageRank with `max_iter` 50
  on a graph planned compressed; a switch to the raw tier at pass 3 against a fixed plan;
  same hash, lower time.

**Safe claims and do-not-claim.** Safe: "Kohn et al. switch execution modes per pipeline
from measured progress and match the best static choice across TPC-H scale factors."
Do not claim the paper handles memory budgets or deterministic results.

**Citation leads.** "Permutable compiled queries" (PVLDB 2020, rejected: compile-time
trade-offs); HotSpot-style tiered compilation (the paper's own analogy).

**Decision proposed.** experiment: pass-boundary extrapolation for the raw copy and the
resident fraction, after 0.1.
