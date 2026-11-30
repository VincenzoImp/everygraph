---
id: just-2014-mutants
title: Are Mutants a Valid Substitute for Real Faults in Software Testing?
authors: René Just, Darioush Jalali, Laura Inozemtseva, Michael D. Ernst, Reid Holmes, Gordon Fraser
year: 2014
venue: FSE 2014, 654-665
doi: 10.1145/2635868.2635929
record: crossref:10.1145/2635868.2635929
fulltext: local copy in the testing corpus (source recorded in docs/research/sota-testing.md)
local: /home/tux/graphlab/papers/testing/2014-just-mutants-real-faults.pdf sha256:264e75e8cc2c62a583b041a4075151549de5b6e95c11cb358147f02d92c6e387
read: full
read_parts: [§1, §2.1-2.6, §3.1-3.3 (Fig. 5, Table 4, Figs 6-9), threats, Table 6]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: [petrovic-2022-mutation, zhao-2026-replication]
---
**Problem and contract.** Is a test suite's mutation score a valid proxy for its ability to
detect *real* faults, independently of code coverage? 357 reproducible real faults from 5 Java
programs (Defects4J's origin), developer test pairs (T_pass, T_fail differing by the
fault-triggering test) and 35,141 generated suites (EvoSuite, Randoop, JCrasher) (§2).
Mutants from Major: constant, operator, branch-condition replacement, statement deletion.

**How it works.** RQ1: for each pair, does T_fail kill more mutants than T_pass, controlling
for statement coverage? RQ2: manual analysis of faults with no coupled mutant. RQ3:
point-biserial and rank-biserial correlation between mutation score and real-fault detection;
Wilcoxon and Â12 with coverage controlled (§2.6).

**Results, with their conditions.**
- 73% of real faults are coupled to at least one mutant (§3.1). Mutation score rose for 362 of
  480 pairs (75%); for the 258 pairs where coverage did not rise, it rose for 153 (59%).
  When coverage did not rise, a triggering test killed 2 more mutants on average; 40% killed
  none (Fig. 5).
- Coupled mutants came mostly from conditional-operator replacement, relational-operator
  replacement and statement deletion (§3.1).
- 27% not coupled: 10% would need stronger or new operators; 17% cannot be coupled to any
  mutant - algorithm modification (37 of 63), code deletion (7), similar method called (5),
  numerical overflow/underflow/NaN (4), context sensitivity (4), contract violations (3)
  (Table 4, §3.2).
- Mutation score correlates positively with real-fault detection, more strongly than statement
  coverage; with coverage controlled the effect size stays large for 4 of 5 programs
  (all but Closure) (Figs 8-9, §3.3).

**Limits.** Authors: 5 well-tested Java programs; faults linked through issue trackers; no
class-level operators. Mine: the faults are those already *fixed by developers and
reproducible by a test*, so the fault population excludes bugs nobody found; correlation is
over generated suites; size of suites was not the control variable (Inozemtseva/Papadakis
later showed size confounds; see zhao-2026-replication).

**Takeaways for Everygraph.**
1. *What a mutation score tells.* That tests notice small syntactic changes in the covered
   code - mostly in conditions and statements. It tells nothing about the 17% of fault kinds
   with no mutant: wrong algorithm, overflow, NaN, wrong-but-similar call. In a graph engine
   those are the expensive ones (wrong tie-break rule, i64 weight overflow in Leiden,
   non-associative float sum). The CI comment in `.github/workflows/mutants.yml` ("never an
   argument that the code is correct") is right; keep it.
2. *Operator choice.* cargo-mutants replaces function bodies with default values and swaps
   binary operators (comparison, boolean, arithmetic) - roughly ROR/LCR plus statement-level
   deletion, the productive classes here (from my knowledge of the tool; not re-checked in
   this pass). No change.
3. *Close the gap with seeded algorithmic faults.* `toy.rs`'s six bugs are the "algorithm"
   class the mutants miss (chunk off-by-one, thread-dependent sum, offset overflow, loop
   convention). Add seeded faults of the uncoupled kinds to real kernels behind a test-only
   feature: overflow in a weight sum, NaN propagation in PageRank, "similar method" (out- vs
   in-adjacency). Where: `crates/everygraph-oracle` seeded-bug suite. Each must be caught by
   ≥ 1 m3-16 relation or reference.
4. Cheapest falsifiable test: run cargo-mutants on `crates/everygraph-kernels` with only the
   oracle's tests; list surviving mutants; check whether any m3-16 relation would kill them.

**Safe claims and do-not-claim.** Safe: "73% of 357 real Java faults were coupled to simple
mutants; 17% could not be". Do not claim a mutation score bounds the residual bug count, or
that a high score shows algorithmic correctness.

**Citation leads.** Papadakis et al., "Are mutation scores correlated with real fault
detection?" (ICSE 2018); Inozemtseva & Holmes, "Coverage is not strongly correlated with test
suite effectiveness" (ICSE 2014); Laurent et al. on mutants and real faults (2022, verify);
Defects4J.

**Decision proposed.** adopt as the interpretation rule for cargo-mutants results; experiment
with seeded uncoupled-class faults.
