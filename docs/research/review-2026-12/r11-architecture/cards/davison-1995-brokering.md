---
id: davison-1995-brokering
title: Dynamic Resource Brokering for Multi-User Query Execution
authors: Diane L. Davison, Goetz Graefe
year: 1995
venue: SIGMOD 1995, pp. 281–292
doi: 10.1145/223784.223845
record: Crossref 10.1145/223784.223845
fulltext: owner download (2026-11-30)
local: /home/tux/graphlab/papers/r11-architecture/1995-davison-brokering.pdf sha256:96f01e8f3a766155ba2be15c0b340632490e8e9451ae2c3975b8496f16ef7c85
read: full
read_parts: [§1–§7, Figs. 2–9, Tables 1–3; the cost function T(M) is in the thesis [Dav95], not in the paper]
retrieved: 2026-11-30
area: r11-architecture
cites: [davison-1994-mcrhj]
cited_by: []
---
**Problem and contract.** Many hash-join queries share one machine. Divide memory and disk
bandwidth among the running operators, and decide when a new query may start, so that
mean slowdown (multi-user time / single-user time) is low and spread evenly (fairness =
standard deviation of the slowdowns).

**How it works.**
- A *broker* sells resources to operators in a currency derived from the objective, so
  maximum profit = best performance (§3). Operators bid repeatedly while they run (every 5
  s, before a spill, before each overflow file) and must adapt to more or less memory; the
  broker never takes an operator below its minimum (§3, §4.4).
- Currency = **Return on Consumption** (Yu and Cornell 1993): ROC(M) = (T(Mmin) − T(M)) /
  (M·T(M) − Mmin·T(Mmin)), the time saved per unit of extra *space-time* (§4.2).
- ROC curves have a "hook": just above the minimum, extra memory buys less than the
  baseline. So each join has a *minimum effective allocation* below which it is not cut,
  and an initial allocation at its highest ROC; small joins get their maximum, large ones
  their minimum, and large ones may buy idle memory until a higher bidder needs it
  (§4.2.1, Fig. 2).
- **Memory first, then disk bandwidth** (§4.2.2): memory fixes the amount of I/O work, so
  it is decided first; then I/O buffers (for asynchronous I/O) are given with a second ROC
  that peaks at 4 buffers (Fig. 3). Disk ROC differs little between joins, so "a simple
  policy such as equal allocation would be effective" for it.
- Only the highest bidder buys and only the lowest sells, to avoid chains of reallocation
  (§4.4). Admission picks the waiting query with the highest slowdown (§4.3).

**Results, with their conditions.** Simulator (Awesime), 50 MIPS CPU, **8 MB memory**,
6 disks, two-way joins only, 3 hours simulated, 90% confidence within a few percent
(Table 1, §6). Against ROC (Yu–Cornell, fixed allocations, FCFS) and Class (Mehta–DeWitt),
both brokers give the lowest and most stable slowdown and fairness as users grow
(Figs. 4, 8, 9). Queries saw 2.16–8.12 memory changes each on average. Bid overhead about
0.01% of CPU (from the thesis).

**Limits.** Simulation only, tiny memory, two-way joins, no pipelines. Multi-user: the
objective is fairness across queries, not one job under a budget. T(M) is not given.

**Takeaways for Everygraph** (T4: dividing one budget among holders of one plan).
- **Price memory by space-time, not by bytes.** ROC divides the time saved by memory ×
  duration. This is the measure T4's "saving per GiB" lacks when holders live for
  different phases (the case where Nag–DeWitt's per-phase greedy lost): a holder that
  lives for one phase costs less than one that lives for the whole run.
- **Curves are not concave near the minimum** (the hook). A greedy by slope from the
  minimum can stop too early; evaluate each holder's best point (initial allocation) and
  its minimum effective allocation, as T4's corrected form (exact solution or grid)
  already does.
- **Memory first, I/O buffers second, and equal I/O shares are good enough**: matches
  davison-1994-mcrhj's window floor; the read-ahead window gets its floor, not a share of
  the optimization.
- Where: `planner/` cost model (T4); cost: a change of formula; test: on E2's two holders,
  compare the division by saving/GiB and by saving/(GiB·s) on a two-phase run.
- Not applicable: bidding, admission and run-time reallocation (one job, budget known at
  plan time; T12 adapts only at pass boundaries).

**Safe claims and do-not-claim.** Safe: "a broker using return on consumption (time saved
per space-time) beat fixed allocations in simulation, with memory decided before I/O
bandwidth (Davison and Graefe 1995, §4.2, §6)". Do not quote its numbers as real-system
results.

**Citation leads.** Yu and Cornell 1993, "Buffer management based on return on
consumption", VLDB Journal 2(1) (the ROC definition); Mehta and DeWitt VLDB 1993; Pang et
al. SIGMOD 1994 (PMM).

**Decision proposed.** adopt the space-time measure into T4's cost; reject the broker
mechanism.
