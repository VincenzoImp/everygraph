---
id: blelloch-2012-greedymis
title: "Greedy Sequential Maximal Independent Set and Matching are Parallel on Average"
authors: Guy E. Blelloch, Jeremy T. Fineman, Julian Shun
year: 2012
venue: SPAA 2012
doi: 10.1145/2312005.2312058
record: crossref doi:10.1145/2312005.2312058; unpaywall (OA copy arXiv 1202.3205)
fulltext: https://arxiv.org/abs/1202.3205
local: /home/tux/graphlab/papers/r4-maps/2012-blelloch-greedymis.pdf sha256:43c6a1749861b0768515b62a54b63b527766152f25087d2f581c2c29e1680fcd
code: none read (PBBS has implementations)
read: full
read_parts: [§1–7 (all), Figs. 1–4; round 2 read §1–2 only, round 3 (2026-11-30) read the rest]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: []
---
**Problem and contract.** The sequential greedy MIS visits vertices in a fixed order π and
takes a vertex if no earlier neighbour was taken: the *lexicographically first MIS*.
Can it run in parallel and return **the same set**?

**How it works.** Algorithm 2 takes, in each step, every vertex with no earlier
undecided neighbour (the roots of the "priority DAG"), adds them to the MIS and removes
them and their neighbours (§3). It returns the sequential result for *any* order and any
schedule that respects the dependences (induction on the order, §3). The number of steps
is the *dependence length*; it is at most the longest path in the priority DAG and can be
far less (a complete graph has an Ω(n) path but dependence length O(1), §3). Algorithm 3,
the one implemented, processes a **prefix** of the remaining order at a time: prefix 1 is
the sequential loop, prefix n is Algorithm 2; the prefix size trades redundant work for
parallelism (§4). A linear-work version keeps the root set and checks parents lazily
(Lemmas 4.1–4.2).

**Results, with their conditions.**
- Theorem 3.5: for a **uniformly random** order, the dependence length is
  O(log Δ · log n) = O(log² n) w.h.p., for any graph. The proof needs the randomness of
  the order in both lemmas (degree reduction, Lemma 3.1; short paths in a prefix,
  Lemma 3.3).
- For an arbitrary order the lexicographically first MIS is P-complete, even to
  approximate its size (§1, refs 6, 13).
- Experiments (§6): random graph n = 10⁷, m = 5 × 10⁷ and rMat n = 2²⁴, m = 5 × 10⁷;
  32-core Nehalem, 64 GB, Cilk++. Prefix MIS is 4–8× faster than their best Luby and
  14–17× faster at 32 cores than at 1; it beats the serial loop from 2 cores up. The
  orders in the experiments are random.

**Limits.** No bound and no experiment for a structured, non-random order. Shared memory
only; nothing on out-of-core or partitioned execution.

**Takeaways for Everygraph.** Our label rule (spec § 3.4) is a lexicographically first
MIS on the overlap graph of the label boxes of one zoom, in a fixed order: labels already
on first, then depth, size, id. So:
- *Same bytes in parallel: yes.* Algorithm 2 or 3 (prefixes of our fixed order) returns
  exactly the sequential labels, whatever the thread count. This is a property of the
  schedule, not of the order, so it holds for us (§3, the induction argument).
- *Bounded rounds: not shown.* The O(log² n) bound needs a random order. A row of
  equal-size labels in id order is a chain. Whether our overlap graphs have long chains
  is an empirical question: count the dependence length per zoom on lj (X8 below).
- *Zooms stay sequential.* Each zoom starts from the labels already on, so zoom z needs
  z − 1. Parallelism is inside a zoom.
- *Bounded memory.* The paper is shared-memory. For a tile-partitioned builder the same
  result needs Algorithm 2's rounds with an exchange of decided boxes across tile borders
  each round (a halo of one box size), not an independent pass per tile. Contrast
  tao-2021-kyrixs, whose border fix-up does **not** reproduce the global greedy result.
- *Random tie-break.* A seeded random order *inside* equal (depth, size) keeps
  determinism and makes ties behave like the theorem's case. It changes which labels win
  among equals; decide in #69 only if X8 finds long chains.

**Safe claims and do-not-claim.** Safe: "a parallel greedy MIS returns the sequential
result for any fixed order; for random orders in O(log² n) rounds w.h.p. (Thm 3.5);
4–8× faster than Luby on 32 cores (§6)". Do not claim a round bound for our fixed order,
and do not claim it applies to a partitioned or out-of-core builder without the border
exchange.

**Citation leads.** Fischer–Noever (tight O(log n) analysis, SODA 2018); Blelloch et al.
"Internally deterministic parallel algorithms can be fast" (PPoPP 2012, ref 2); PBBS.

**Decision proposed.** adopt for #69's label stage: Algorithm 3 over our fixed order,
same bytes as the serial rule; measure the dependence length per zoom on lj (X8) before
claiming a speed-up.
