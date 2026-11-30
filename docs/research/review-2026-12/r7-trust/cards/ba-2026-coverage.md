---
id: ba-2026-coverage
title: Metamorphic Coverage
authors: Jinsheng Ba, Yuancheng Jiang, Manuel Rigger
year: 2026
venue: ISSTA 2026 (PACMSE 3(ISSTA), art. ISSTA013, pp. 293-315)
doi: 10.1145/3832104
record: crossref:10.1145/3832104 (arxiv:2508.16307v2)
fulltext: https://arxiv.org/pdf/2508.16307
local: /home/tux/graphlab/papers/r7-trust/2025-ba-metamorphic-coverage.pdf sha256:75bd5c1399aff5c9a409696d570a22361383d7954c394a36ef2ba5a0e8d675ff
read: partial
read_parts: [abstract, §1, §4 definition (from §1 example), evaluation Q1 (Fig. 2, Table 3), Q2 head, Q4 (guidance, Fig. 3), threats]
retrieved: 2026-11-30
area: r7-trust
cites: [rigger-2020-norec, rigger-2020-tlp, segura-2016-survey]
cited_by: []
---
**Why here.** Lead from the area lead (d). It is a 2025/26 result that line coverage and
mutation score are poor ways to rank metamorphic relations - directly useful for ordering
m3-16's relations.

**Problem and contract.** How to judge a metamorphic testing method *before* a long bug hunt.
Bug counts are a posteriori and hard to de-duplicate; line coverage cannot tell relations
apart; mutation testing is expensive and saturates (§1).

**How it works.** Metamorphic Coverage (MC) of a source/follow-up pair is the symmetric
difference of their coverage sets, Cov(t1) △ Cov(t2), accumulated over a run (§1 example:
for |x - y|, swapping x and y covers both branches differently, MC = {3, 5}; adding a constant
to both gives MC = ∅ and cannot find the bug). Any coverage criterion can be used.

**Results, with their conditions.** Five MT methods for DBMSs, compilers and solvers; 64 bugs
with known fixes; 60-core machine, 10 repetitions (§5).
- The code measured by MC overlaps the fix of 50 of 64 bugs (Q1).
- Pearson correlation of MC with bug numbers above 0.9 for SQLite and DuckDB, 0.13 above line
  coverage on average; TVM and CVC4 excluded for too few bugs (Q1, Table 3). Mutation score was
  "consistently approaching 100%" and was dropped as uninformative.
- MC is 4x more sensitive than line coverage, 6x smaller in value, 359x cheaper than mutation
  score (abstract, Q2-Q3).
- As fuzzing feedback in SQLancer for NoREC and TLP, 24 h × 10 runs: 6.2 bugs on average vs
  4.4 with code-coverage guidance (+41%), query-plan guidance 6.5; better on 10 of 11 targets
  (Q4, Fig. 3).

**Limits.** Same group as the methods evaluated; "bugs" in 24-h runs are counted with
SQLancer's tooling, and the paper itself says unique logic bugs are hard to identify;
correlations rest on few points per system. Overlap "with the fix" is a weak test because MC
still covers a sizeable part of the code.

**Takeaways for Everygraph.**
1. *Rank m3-16's relations cheaply (decision 1).* For each relation, run source and follow-up
   under `cargo llvm-cov` on the CI corpus, compute the symmetric difference of covered
   lines in `everygraph-kernels` and `everygraph-format`, and order relations by it. Expected,
   from the principle: R5 (reverse: in-adjacency path), R3 (subgraph: different sizes and
   chunking), R7 (weights: weighted paths) high; R1 (relabel) and R12 (isolated nodes) low.
   Cost: one script; coverage tooling runs on free runners. Falsifiable: compare the MC ranking
   with each relation's kill count on seeded bugs and cargo-mutants mutants; if they disagree,
   trust kills.
2. *Make follow-ups differ on purpose.* Run the follow-up under another configuration (other
   source, regime, thread count) so the pair's coverage differs; this raises MC by design and
   joins m3-16 with the determinism grid (chen-2018-metamorphic, takeaway 3).
3. Mutation score of a bug-finding suite saturates: another reason not to use it to compare
   oracle families (just-2014-mutants, zhao-2026-replication).

**Safe claims and do-not-claim.** Safe: "relations whose source and follow-up runs cover
different code found more bugs in five MT methods (Ba et al. 2026)". Do not claim MC predicts
bugs in graph kernels; untested there.

**Citation leads.** Query Plan Guidance (Ba & Rigger; used as a baseline in Q4; venue not checked); Cao et al. on dissimilarity
of executions (via segura-2016-survey); Asrafi et al. on coverage and MR effectiveness.

**Decision proposed.** experiment (MC ranking of R1-R12 as part of m3-16's per-relation report).
