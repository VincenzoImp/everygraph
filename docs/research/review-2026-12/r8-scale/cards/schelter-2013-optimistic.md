---
id: schelter-2013-optimistic
title: "\"All roads lead to Rome\": Optimistic recovery for distributed iterative data processing"
authors: Sebastian Schelter, Stephan Ewen, Kostas Tzoumas, Volker Markl
year: 2013
venue: CIKM 2013, pp. 1919–1928
doi: 10.1145/2505515.2505753
record: crossref:10.1145/2505515.2505753
fulltext: https://deem.berlin/pdf/db0247-schelterPS.pdf (author group copy)
local: /home/tux/graphlab/papers/r8-scale/2013-schelter-optimistic.pdf sha256:95bdf6c12f9309d7258c983d8a26e2e52725942457755edf198ba8832824763f
read: partial
read_parts: [abstract, §1–2 (rollback vs optimistic), §4 (compensation in data flow plans, Figs. 5–6, Algs. 1–2 for PageRank and connected components), §5 blueprints, §6 results summary]
retrieved: 2026-11-30
area: r8-scale
cites: []
cited_by: []
---
**Problem and contract.** Recover iterative fixpoint computations (PageRank, connected
components, others) after a failure without checkpoints.

**How it works.** A user-defined *compensation function* resets the lost part of the state
to a consistent state from which the algorithm still converges: PageRank re-spreads the
lost rank mass uniformly and rescales the rest (Alg. 1); connected components resets lost
vertices to their own id (Alg. 2). The iteration then continues. No state is written
during failure-free runs.

**Results.** Failure-free: 2–5× faster than pessimistic (checkpointing) recovery, whose
checkpointed iterations took up to 5× longer (§2). With failures it recovers fast in most
cases (§6).

**Limits.** The result after a failure is a different point on the path to the fixpoint:
the same fixpoint for monotone problems, an approximation within tolerance for PageRank.

**Takeaways for Everygraph.**
1. *Under D14, optimistic recovery is exact only for kernels with a unique fixpoint reached
   monotonically*: min-label WCC, BFS levels, SSSP distances, k-core. For them a resume
   may restart from any saved or partial state and still give identical bits. For
   PageRank (fixed iterations or tolerance), Leiden and LPA, a resume needs the exact state
   at an iteration boundary.
2. *Cost of exact checkpoints is small for us*: the per-node state (n·w bytes) at an
   iteration boundary, written sequentially, versus a pass over the edges per iteration.
   Where: m9-18, and a general "resume" contract per operation in the capability sheet
   (r2 / r11). Test: kill PageRank on Friendster after iteration k, resume from the saved
   vector, compare the digest with an uninterrupted run.

**Safe claims and do-not-claim.** Safe: "compensation resumes connected components and
PageRank without checkpoints (Schelter et al. 2013, §4)". Do not claim bit-identical
results for PageRank after compensation.

**Citation leads.** Dudoladov et al. SIGMOD 2015 demo; Zorro (SoCC 2015); Shen et al.
VLDB 2014; Pregel checkpointing.

**Decision proposed.** adopt (the per-kernel split: free resume for monotone fixpoints,
exact snapshot for the rest).
