---
id: hay-2008-resisting
title: Resisting structural re-identification in anonymized social networks
authors: Michael Hay, Gerome Miklau, David Jensen, Don Towsley, Philipp Weis
year: 2008
venue: PVLDB 1(1), VLDB 2008
doi: 10.14778/1453856.1453873
record: openalex:W2124849257
fulltext: https://scholarworks.umass.edu/bitstreams/e4846f9d-1df0-470a-b02a-66fc77cefa18/download (UMass ScholarWorks)
local: /home/tux/graphlab/papers/r10-users/2008-hay-resisting.pdf sha256:565852b8687a1daff75c5b10f2a4e395e16323b169c5c2eb964b22d8ff52edba
read: full
read_parts: [§1–8, Table 1, Fig. 1–4, Fig. 8 caption, Prop. 1–2, Def. 1–3, Thm 3]
retrieved: 2026-11-30
area: r10-users
cites: [backstrom-2007-wherefore, liu-2008-identity]
cited_by: [ji-2017-survey, wang-2019-graphprotector, liu-2008-identity]
---
**Problem and contract.** How much does the structure around a node identify it in a naively
anonymized graph (ids replaced by random ones), and how to publish a graph that resists this.
Adversary knowledge is local structure of a target: vertex refinement queries H_i (H1 = degree,
H2 = multiset of neighbour degrees, ...; closed world), subgraph queries (k edge facts; open
world), hub fingerprints (distances to known hubs). Risk measure: candidate set size.

**How it works.** (1) Measures candidate sets on three small real graphs (Table 1: Hep-Th 2,510
nodes / 4,737 edges; Enron 111 / 287; Net-trace 4,213 / 5,507). (2) Proposes **graph
generalization** (§6): partition the nodes, publish only each partition's size and the edge
count d(X,Y) inside and between partitions ("supernodes" and "superedges", Def. 3). The analyst
samples graphs uniformly from the possible worlds W(G) consistent with these counts. Partitions
must have at least k nodes; the partition is chosen by simulated annealing to maximise
likelihood (§6.3), O(n^2) total.

**Results, with their conditions.** Table 1: fraction re-identified (candidate set of 1) under
H1 / H2 is 0.002 / 0.404 (Hep-Th), 0.027 / 0.739 (Enron), 0.006 / 0.111 (Net-trace): degree alone
identifies few nodes, degree of neighbours identifies many. Hubs are distinctive but do not
re-identify many neighbours (§1 contributions). Thm 3: in power-law random graphs H_i classes stay
Θ(n) — sparse random structure protects; real graphs do not behave like this. §6.2: because only
counts per partition are published, "it is never possible for the adversary to distinguish
between individuals in a partition", so cand(x) ≥ k for any structural adversary; partition
membership itself can be bounded through min/max feasible degrees. Fig. 8: at k = 10 sampled
graphs keep degree, path length, transitivity, resilience and infection curves close to the
original; distortion grows slowly with k (read from the figure, no table).

**Limits.** Graphs of at most 4,213 nodes; runtime O(n^2), "a few hours" for Net-trace (§6.3).
The guarantee is for identity only, for a single release, and assumes the published counts are
the only output. It says nothing about edge disclosure inside a block: when d(X,Y) is 0 or
|X||Y| (or d(X,X) is 0 or |X|(|X|−1)/2) the block has one possible world and every pair in it
is known. Active attacks (Backstrom) are excluded (§7). Utility judged by eye from figures.

**Takeaways for Everygraph.**
- A `reveal="summary"` map as specified in `docs/spec/egmap.md` § 7 (no node records, region
  sizes, `internal`, `volume`, sibling pair weights) **is a Hay-style generalized graph over the
  leaf regions, plus coarser sums of it.** Every number in it is a sum of leaf-level d(X,Y) and
  sizes, so it holds no more than the leaf generalization. Hay § 6.2 then supports one claim:
  with every leaf region (including `aggregate` and `other`) of at least k nodes, structure in the
  file cannot narrow a person below k candidates. Where: m5-15 acceptance and the
  DECISIONS row. Cost: none beyond m5-15. Test: for every leaf, nodes ≥ k; no field below
  region level.
- m5-15's reconstruction test should also flag **degenerate blocks** (density 0 or 1 inside a
  region or between two siblings, and small regions with `2·internal = volume`), because Hay's
  guarantee does not cover them: they disclose every pair. Cheap: one pass over the region table
  and matrices. Option: merge such blocks or round their weights; at minimum report them.
- Hay's partition is chosen for privacy; ours is Leiden's. That is fine for the k bound, but
  the k bound must be enforced after the fact by merging (m5-15), which is what the plan says.

**Safe claims and do-not-claim.** Safe: "a summary map shows groups of at least k nodes and
exact counts between them; from the file alone, structure cannot single out a node among fewer
than k" (single release, k enforced on every leaf). Do not claim: "anonymized", "private",
"no relationship can be inferred", or anything about several releases.

**Citation leads.** Zhou & Pei (k-neighbourhood anonymity, ref. [31]); Zheleva et al. (link
disclosure, ref. [30]); Ying & Wu (randomization, ref. [29]); Korolova et al. (neighbourhood views,
ref. [16]); the authors' earlier technical report (ref. [14]).

**Decision proposed.** adopt — as the formal basis and the limit of the m5-15 claim.
