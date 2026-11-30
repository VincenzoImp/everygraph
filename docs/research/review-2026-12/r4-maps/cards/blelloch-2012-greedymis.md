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
read: partial
read_parts: [abstract, §1 (introduction, P-completeness note), §2 (Algorithm 2 and dependence length definition), statement of the main theorem]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: []
---
**Problem and contract.** The sequential greedy MIS visits vertices in a fixed order π and
takes a vertex if no earlier neighbour was taken: the *lexicographically first MIS*.
Can it run in parallel and return **the same set**?

**How it works.** Algorithm 2 takes, in each round, every vertex whose higher-priority
neighbours are all decided, and returns the same MIS as the sequential loop (§2). The
number of rounds is the *dependence length*, bounded by the longest decreasing-priority
path in the priority DAG.

**Results.** For a random order, the dependence length is O(log² n) with high
probability, for any graph (abstract). For an arbitrary order, finding the
lexicographically first MIS is P-complete (§1): no polylog bound exists in general.

**Limits.** The bound needs a random order.

**Takeaways for Everygraph.** Our label rule (spec § 3.4) is exactly a lexicographically
first MIS on the overlap graph of label boxes at one zoom, in a fixed, *non-random*
priority (depth, then size, then id). So:
- a parallel builder can give byte-identical labels with Algorithm 2's rounds;
- but the number of rounds is not bounded by this theorem: a row of equal-size labels
  ordered by id is a chain. The overlap graph is geometric and local, so a tile-by-tile
  sweep with a halo, resolving chains inside each connected component of overlaps, is the
  bounded-memory form; its cost depends on component sizes, which can be counted on lj.
- Adding a seeded random tie-break *inside* equal (depth, size) keeps determinism and
  gives the theorem's bound for ties; it changes which labels win among equals. Where: #69.
  Test: count overlap-component sizes per zoom on lj's labels.

**Safe claims and do-not-claim.** Safe: "parallel greedy MIS can return the sequential
result; for random orders in O(log² n) rounds (SPAA 2012)". Do not claim a round bound
for our fixed order.

**Citation leads.** Fischer–Noever (tight analysis of greedy MIS rounds, SODA 2018);
PBBS benchmark suite; deterministic parallelism (Blelloch et al. PPoPP 2012).

**Decision proposed.** adopt for #69's label stage (Algorithm 2 or a component sweep);
experiment on lj for component sizes.
