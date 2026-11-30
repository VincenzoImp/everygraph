---
id: loscher-2017-targeted
title: Targeted Property-Based Testing
authors: Andreas Löscher, Konstantinos Sagonas
year: 2017
venue: ISSTA 2017, 46-56
doi: 10.1145/3092703.3092711
record: crossref:10.1145/3092703.3092711
fulltext: local copy in the testing corpus (source recorded in docs/research/sota-testing.md)
local: /home/tux/graphlab/papers/testing/2017-loscher-targeted-pbt.pdf sha256:40ac259004fd8395f942ded40f83cc766cfe7c98732b1ae1b5bfc28ab24d726f
read: full
read_parts: [§1-6 (case studies 6.1-6.3, Table 1, Figs 4, 6), §7 related work skimmed]
retrieved: 2026-11-30
area: r7-trust
cites: [claessen-2000-quickcheck]
cited_by: []
---
**Problem and contract.** PBT with random inputs rarely hits failures that need a rare input
shape. Targeted PBT adds a user-supplied *utility value* (UV) per test; a search strategy uses
past inputs and UVs to pick the next input, to falsify properties of the form f(i) < t (§3, §5).

**How it works.** In PropEr (Erlang): `?FORALL(I, ?TARGET(Params), ... ?MAXIMIZE(UV), UV < T)`.
Strategies: hill climbing (keep the best input, sample a neighbour; §4.1) and simulated
annealing with linear or re-heating temperature (§4.2). The user writes a first-input
generator and a neighbourhood generator (e.g. for graphs: pick a new size, add and remove
random edges; Fig. 2). Hill climbing is a local search; the authors note the graph example is
convex, hence easy (§4.1).

**Results, with their conditions.** One core of an i7-4600U, 8 GB (§6).
- Graph of 42 nodes, property "max distance from the sink < 21": random PropEr found no
  counterexample in 100,000 tests, repeated 1,000 times; hill climbing found one in every run,
  after 17,666 tests on average (§4.1).
- Sensor network energy (simulated, 23.5 s per test): random PBT 1,188 tests (7 h 46 m) on
  average; Target with SA about 200 tests (2 h 12 m), 3.5x faster (§6.1, Fig. 4).
- Routing trees: after 1,000 tests the worst SA run beat the best random run after 10,000
  tests (1,000 runs; §6.2, Fig. 6).
- IFC stack machine (Hriţcu et al. bugs): mean time to failure 999 ms for random PBT with the
  hand-tuned ByExec generator, 334 ms for Target with a naive list generator, 78 ms for Target
  with ByExec (Table 1; 1,000 runs, up to 10^6 tests each).

**Limits.** Authors: needs a UV that grows toward failure, and a neighbourhood function
(§3, §4.2). Mine: the motivating property is a threshold on a monotone quantity; for logic
bugs (wrong answers) there is rarely a UV. Table 1 has no spread, only means. No comparison
with coverage-guided fuzzing.

**Takeaways for Everygraph.**
1. *Use it where a UV exists: resources.* Untracked heap bytes per node (m3-10, counting
   allocator), recursion/frontier depth, iterations to converge (PageRank, Leiden passes),
   spill bytes. These are deterministic counters, not times. Where: `crates/everygraph-memtest`
   (it already has a "hill-climb search", per the brief) and a proptest-side helper for kernel
   counters. Cost: ~100 lines over existing generators (Fig. 2's neighbourhood = add/remove
   edges, change n).
2. *Do not use it for m3-16's logic relations* except through a proxy UV such as GraphFuzz's
   output features (yan-2025-graphfuzz) or metamorphic coverage (ba-2026-coverage).
3. *Graph shapes that random generation misses.* Long paths and deep BFS levels are exactly
   the example here; our families include Path and Tree, so the gap is narrower than in
   PropEr's uniform edge lists. Cheapest test: does random `arb_graph(60)` ever produce BFS
   depth ≥ 30 in 10,000 cases? If yes, targeting adds little for depth.
4. Fixed seed in CI (1-3 minutes); longer searches nightly; commit found inputs as corpus.

**Safe claims and do-not-claim.** Safe: "search guided by a utility value found a rare graph
in ~17,700 tests where 10^5 random tests never did (one property, 1,000 repetitions)". Do not
generalise the speed-ups to properties without a monotone utility.

**Citation leads.** Hriţcu et al. [15] (the IFC stack machine and its bugs); (from memory,
verify) Löscher & Sagonas, "Automating targeted property-based testing" (ICST 2018);
Lampropoulos et al., FuzzChick, "Coverage guided, property based testing" (OOPSLA 2019);
Etna (arXiv 2603.27002, checked via arXiv API).

**Decision proposed.** adopt for resource properties (m3-10); reject for logic relations unless
a UV is found.
