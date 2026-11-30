---
id: nag-1998-memalloc
title: Memory Allocation Strategies for Complex Decision Support Queries
authors: Biswadeep Nag, David J. DeWitt
year: 1998
venue: CIKM 1998, pp. 116–123
doi: 10.1145/288627.288647
record: Crossref 10.1145/288627.288647
fulltext: owner download (2026-11-30); a page scan with no text layer
local: /home/tux/graphlab/papers/r11-architecture/1998-nag-memalloc.pdf sha256:df9d3f06f6ec7d48fa895f7770397151f1cf9d90599285985115b6844bc4b8ee
read: full
read_parts: [all 8 pages, §1–§7, Figs. 1–12, read as page images (tesseract is not installed, so no OCR text was made); numbers below are read off bar charts and are approximate]
cites: []
cited_by: []
retrieved: 2026-11-30
area: r11-architecture
---
**Problem and contract.** One query plan with several hash joins and a group-by gets a
fixed memory grant M, smaller than the sum of its operators' maximum needs. Split M among
the operators so that the query finishes soonest. The plan and its schedule are fixed
first ("two phase": optimize, then allocate memory), because putting memory into the
optimizer explodes the plan space and makes plans unstable (§2).

**How it works.**
- The schedule cuts a left-deep plan into *shelves*: sets of operator phases that run at
  the same time (Fig. 2). A hash join's build is in one shelf and its probe in the next,
  and the probe keeps the build's memory (no pre-emption; §3).
- Constraints: each operator gets between its minimum and maximum; each shelf's sum is at
  most M (Defs. 3.5–3.6).
- The cost of hybrid hash join and of hash aggregation is linear in the memory given,
  between minimum and maximum (cost model of Fig. 4; measured in Paradise, Figs. 5–6:
  observed time against memory is close to a straight line). The slope is the operator's
  *benefit* per page (Results 4.1–4.2).
- Four algorithms (§4):
  - EQUAL: per shelf, split the excess over the minimums equally.
  - BENEFIT: per shelf, give the excess to the operators with the steepest slope first.
  - LINEAR: one linear program over all operators and all shelves (maximize the sum of
    benefit × memory; simplex). Optimal for the model.
  - SMALL: per shelf, give the excess to the operators with the smallest maximum first
    (they tend to have the steepest slope, and they fill up and release memory soon).
- The slopes are calibrated per machine by least squares over 15 runs per operator type
  (§5.1).

**Results, with their conditions.** Paradise on a 200 MHz Pentium Pro, 128 MB RAM, a
32 MB buffer pool on purpose; random queries over 4, 6 and 8 tables of about 300,000
tuples; 10 queries per set, 5 runs each, geometric mean (§5.2).
- Order, best to worst, in all three sets: LINEAR, SMALL, EQUAL, BENEFIT (Figs. 7–9).
  Approximate times from the bars: 4 tables ≈ 155, 190, 300, 400 s; 6 tables ≈ 260,
  320, 450, 550 s; 8 tables ≈ 350, 420, 550, 680 s.
- BENEFIT, the greedy by slope, lost even to EQUAL. Cause (§5.3): it decides one shelf at
  a time; a join it starved in shelf i holds little memory, and one it fed in shelf i
  keeps that memory into shelf i+1, where a steeper join then cannot get it. Its memory
  utilization was the lowest (Figs. 10–12).
- The query's benefit function (Eq. 5) correlated negatively with time in every
  experiment, so the linear model ranked the allocations correctly.
- Allocation time: milliseconds, even for LINEAR.

**Limits.** One query; a uniprocessor; synthetic tables; costs assumed linear; no
pre-emption of memory between phases; sizes of intermediate results must be known (the
paper says SMALL is less sensitive to their errors). §6 extends LINEAR to shared-nothing
clusters on paper only.

**Takeaways for Everygraph.**
- This is the closest published work to the division of § 2.5, and it qualifies rule 2
  ("divide the rest greedily by saving per byte"). A greedy by slope is optimal only when
  there is *one* capacity constraint (a fractional knapsack). When holders live in
  different phases and some keep their memory from one phase into the next, there are
  several constraints, and a phase-by-phase greedy lost to equal shares here.
- Everygraph's holders are few and their savings are piecewise linear (§ 2.5 table), so
  the exact answer is a small linear program over (holder, phase), or simply a search over
  a small grid of divisions with the cost model. Either is microseconds. Keep the greedy
  only for the case where all holders live for the whole run.
- Calibrate slopes per machine by a least-squares fit over a few runs: the same method E3
  needs for C and B.

**Safe claims and do-not-claim.** Safe: "With linear costs, an LP division of memory beat
equal shares and a phase-by-phase greedy by benefit; the greedy was worst (Nag and DeWitt
1998, Figs. 7–9)." Do not quote the bar heights as exact numbers: they were read off the
figures.

**Citation leads.** Yu and Cornell 1993 (return on consumption, the basis of SMALL);
Mehta and DeWitt 1993 (memory for multiple query workloads); Davison and Graefe 1994
(memory-contention responsive hash joins); Zeller and Gray 1990 (adaptive hash join).

**Decision proposed.** adopt as a correction to T4's rule 2.
