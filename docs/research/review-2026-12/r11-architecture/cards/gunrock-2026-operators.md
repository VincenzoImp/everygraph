---
id: gunrock-2026-operators
title: Gunrock (essentials) — problem and enactor structure, operators with selectable load-balancing schedules
authors: Gunrock contributors
year: 2026
venue: software
code: https://github.com/gunrock/gunrock @ 845c062d40afabc72d129634c556d7d72bb7c68c (Apache-2.0)
record: https://github.com/gunrock/gunrock @ 845c062d; paper: Wang et al., "Gunrock: GPU graph analytics", ACM TOPC 2017 (not looked up)
read: code
read_parts: [include/gunrock/framework/operators/configs.hxx:20-113, include/gunrock/framework/operators/ (listing), include/gunrock/algorithms/bfs.hxx:30-149, line counts of algorithms/bfs.hxx, algorithms/pr.hxx, examples/algorithms/bfs/bfs.cu]
retrieved: 2026-11-30
area: r11-architecture
cites: []
cited_by: []
---
**Problem and contract.** A GPU graph framework (GPU ideas only, as the handoff asks). An
algorithm is a `param_t`, a `result_t`, a `problem_t` (data, `init`, `reset`) and an
`enactor_t` (`prepare_frontier`, `loop`, convergence) (`bfs.hxx:30-149`).

**How it works.** The loop body calls bulk-synchronous operators on lambdas: `advance`,
`filter`, `uniquify`, `neighborreduce`, `for`, `batch` (operators directory). Each operator
takes a schedule from enums (`configs.hxx`):
- load balancing: thread-, warp- or block-mapped, bucketing, merge-path
  (`:52-58`);
- direction: push, pull, or push-pull optimized (`:78-82`);
- frontier input and output type (`:66-71`);
- filter algorithm (`:93-98`).

The BFS reads the load-balancing choice and the filter choice from run-time options
(`bfs.hxx:139-145`). So schedule choices are parameters of the operator call, set by the
user, not by a planner.

**Results, with their conditions.** Counts only: BFS 217 lines, PageRank 268, the BFS
example driver 132 (`wc -l`). 16 algorithm directories under `examples/algorithms/`.

**Limits.** No cost model chooses the schedule; no memory accounting beyond device
vectors; GPU-only.

**Takeaways for Everygraph.**
- The same separation as GraphIt's, in a library: physical choices are enum parameters of
  the operator, and the algorithm body does not change with them. Everygraph's
  `Settings` is this for the CPU; the planner then chooses what Gunrock leaves to the user.
- The problem / enactor split (state and its reset, apart from the loop) is a form A4's
  primitives could take for iterative kernels. Not needed before a second iterative
  kernel family repeats the pattern.

**Safe claims and do-not-claim.** Safe: "Gunrock's operators take their load-balancing and
direction schedule as enum parameters, chosen by run-time options in its BFS (@ 845c062)."
Do not claim that Gunrock has a planner or chooses schedules by cost.

**Citation leads.** Wang et al., TOPC 2017; Osama et al., "Essentials of parallel graph
analytics" (IPDPSW 2022), not looked up.

**Decision proposed.** monitor; nothing to adopt beyond what `Settings` already does.
