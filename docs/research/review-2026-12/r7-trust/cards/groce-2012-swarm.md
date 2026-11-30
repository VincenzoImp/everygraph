---
id: groce-2012-swarm
title: Swarm Testing
authors: Alex Groce, Chaoqiang Zhang, Eric Eide, Yang Chen, John Regehr
year: 2012
venue: ISSTA 2012, 78-88
doi: 10.1145/2338965.2336763
record: crossref:10.1145/2338965.2336763
fulltext: https://www.cs.utah.edu/~regehr/papers/swarm12.pdf (authors' page; local copy from the earlier review)
local: /home/tux/graphlab/papers/testing/2012-groce-swarm.pdf sha256:d94f33335e555012a2e0669e9800a7e6e0ce5da45593e5747b4b212499470805
read: full
read_parts: [§1-3 (3.1 YAFFS2 Tables 1-3, 3.2 Csmith Table 4, 3.3 Sglib Table 7, 3.4 threats), §4 skimmed]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: [zhou-2021-foundationdb]
---
**Problem and contract.** Random testers usually let every test use every feature (API call,
language construct). Swarm testing instead draws many *configurations*, each omitting a random
subset of features (coin toss per feature), and splits the budget evenly across them (§2).
Claim: more diverse tests, more coverage, more faults, at equal budget.

**How it works.** Two mechanisms (§2): *active suppression* - a feature prevents a behaviour
(pop prevents stack overflow; close prevents a file-descriptor exhaustion bug); *passive
suppression* - features crowd each other out of a finite test. Any k features appear together
in at least one of n configurations with probability 1 - (1 - 0.5^k)^n: with n = 100, 95% for
k = 5; with n = 1,000, 95% for k = 8 and 60% for k = 10 (§2.1). A fresh random configuration
per test is "maybe the best practice when it is possible" (§2.3).

**Results, with their conditions.**
- Stack with a 32-element overflow bug: 1 in 370,000 tests trigger it with equal push/pop;
  about 1 in 16 with swarm (Fig. 1).
- YAFFS2 (15 KLOC), 72 h each arm, 532 sampled mutants: swarm killed every mutant CD killed,
  plus 3 (first experiment) and 2 (second); swarm ran 154 fewer tests; CD covered a few more
  blocks, mostly in rename (Table 1).
- Csmith on 17 versions of 5 C compilers, one week each arm on one machine: 104 vs 73 distinct
  crash messages (+42%); counting only the most buggy version per compiler, 56 vs 37 (+51%);
  swarm had 30% fewer crashing tests overall (Table 4, §3.2).
- Sglib red-black tree (476 LOC, 7 features, length-10 tests): a set of 20 coin-toss
  configurations was worse than the default on every metric; a set of 10 was better (Table 7).

**Limits.** Authors: a feature that holds most complexity (rename) should get p > 0.5; bad
small sets hurt (Table 7); "distinct crashes" are counted by crash messages, an over-count the
authors partly correct. Mine: Csmith is one week, one run per arm; the statistics are over seven
24-hour slices of the same runs, not independent campaigns (klees-2018-fuzzing).

**Takeaways for Everygraph.**
1. *Swarm for graph generators.* Features = decorations and shapes: kept loops, parallel
   events, reciprocal arcs, isolates, weights (dyadic/real), timestamps, shuffled ids/rows,
   hubs near chunk boundaries, unions of components. Our `arb_decorations` already draws each
   decoration per case (0..4 counts, coin-toss bools), which is close to "a fresh
   configuration per test". What is missing: (a) omission of *families* (all cases in a run
   from 2-3 families), (b) loops kept at 15% only (`arb_spec`), so loop-heavy cases are rare.
   Change: per test, coin-toss a feature mask and draw only from enabled families and
   decorations. Where: `crates/everygraph-oracle/src/strategies.rs`. Cost: ~40 lines.
2. *Configurations of the engine too.* Thread counts, chunk sizes, storage sources, budgets:
   the determinism grid already enumerates them; swarm says sample *subsets* per test rather
   than the full grid every time, when the grid is too large for CI.
3. *Hundreds, not tens.* Table 7: use a fresh mask per case, never a fixed small set.
4. Cheapest test: run the six `toy.rs` bugs and a cargo-mutants sample of one kernel under
   current strategies and under swarm masks, equal case count; compare kills.

**Safe claims and do-not-claim.** Safe: "omitting random feature subsets per test found 42%
more distinct compiler crash messages than the tuned default in one week of Csmith". Do not say
swarm always helps (Table 7) or that crash-message counts are bug counts.

**Citation leads.** (titles from memory, verify) Groce et al., "Help, help, I'm being
suppressed!" (ISSTA 2013, triggers and suppressors); Alipour et al., directed swarm testing
(ISSTA 2016); FoundationDB's swarm use (zhou-2021-foundationdb, verified there).

**Decision proposed.** adopt (per-test feature masks in the oracle strategies), then measure.
