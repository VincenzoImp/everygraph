---
title: Leiden: a stopping tolerance that scales with the graph's structure
milestone: F3 · Communities and hierarchy
labels: type:experiment, area:community, P2, risk:medium, size:S
---
**Goal.** Local moving stops by a rule chosen on the six graph families, not on lj alone: a tolerance relative to the level's structure if it wins, today's absolute rule if it does not.

**Context.** Local moving stops when a sweep gains at most `0.01` of modularity on level 0, ten times less per level and per iteration (the lab's rule, kept by {{#m4-01-leiden-production}}). On a low-modularity graph that stops too early. `planted-20x100-80-8` (two thirds of each node's edges leave its block; `crates/everygraph-community/tests/all/leiden.rs`) gives 0.2714 at the default and 0.2914 in the quality mode (deterministic; the test pins them with a small margin since PR #287), against 0.2909 for the best of igraph Leiden, igraph multilevel and NetworkX Louvain (`tests/references.json`). The fast mode moves with the schedule: 0.2422–0.2849 in local runs, down to 0.216 on loaded and arm64 CI runners, so its gate there is 0.19 (PR #299). On the values before PR #287, a first tolerance of `1e-4` raised all three modes, but took about 1.9× as long on lj (exploratory, PR #232).

**Design.** Production practice: igraph and leidenalg iterate until no node moves; NetworKit's PLM and GVE-Leiden stop on a tolerance that falls per pass (GVE-Leiden's tolerance drop). Candidates: a tolerance relative to the level's first-sweep gain, or to the modularity at the start of the level; today's absolute rule as the baseline. An interleaved A/B on the six graph families of {{#m1-10-graph-families}} and the planted graphs of the test: modularity against the seed spread (7 seeds), sweeps, time as a ratio; the deterministic hash at 1, 4 and 16 threads. A candidate wins only if it raises Q beyond the seed spread on a family and lowers it on none.

**Decisions.** If the rule changes, ADR 0015 is amended with the table, the hashes change once, and the tolerance is stated relative to a count or a gain of the run, with no constant that rests on one graph. If it does not change, FINDINGS records why.

**Lane.** An experiment (`experimenter`, Opus high) in the long-run queue; a rule that wins is built by the Community lane's block 5 (`docs/ROADMAP.md`, "F3's and F4's lanes") with {{#m4-12-performance-pass}}.

**Acceptance criteria**
- [ ] The A/B table on the six families and the planted graphs is in FINDINGS with its result file and the seed spread per graph
- [ ] The rule is chosen from it, with one hash at 1, 4 and 16 threads for the chosen rule
- [ ] If a candidate wins, the test's pinned values and gates for `planted-20x100-80-8` (`modularity_is_within_the_gates_of_networkx_and_igraph`) change with it, and ADR 0015 is amended

**Depends on** {{#m4-01-leiden-production}}, {{#m1-10-graph-families}}
