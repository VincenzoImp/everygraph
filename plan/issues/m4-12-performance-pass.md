---
title: F3 performance pass: where deterministic Leiden spends its time, and the known gaps
milestone: F3 · Communities and hierarchy
labels: type:feature, area:community, P1, risk:medium, size:L
---
**Goal.** Find where the time of production Leiden goes, close the gaps that have a known cause, and record each remaining gap to the best known implementation with its cause and an issue.

**Context** (all exploratory unless a result file is named).
- Positions on orkut, 16 threads, official references file (`bench/results/references/20261127T023349Z-2510b9c16c0a.jsonl`): lab async 2.52 s, lab deterministic 5.23 s, GVE-Leiden 1.62 s (f32), NetworKit Leiden 5.55 s. Settings differ per tool; the like-for-like rows come from {{#m4-05-quality-gates}}.
- Deterministic Leiden costs 2.4–3.0× async at 16 threads and 0.95–1.24× at 1 thread (`9f0476a5d069:lab/m1-04-det-leiden-scaling/README.md`): the price is in the parallel execution. Level-0 local moving is 1.5–2.1× async, refinement 1.8–3×, and coarse levels oscillate to the cap of 20 sweeps (lj 6 capped levels, orkut 2). Where the rest goes is not known (REPORT § 11 item 4). Candidates: the fixed cost per sub-round (scatter, barrier, commit) and conflicts a filter would remove (r3 § 2.5).
- Production Leiden against `lab/b2-leiden` at 16 threads, raw CSR, same rule: deterministic 1.27–1.59×, fast 1.4–1.9× (lj and orkut, PR #232). Largest known cause: the edge-map framework's fixed cost per frontier run of 256 nodes (four lock operations; about 15,600 runs per level-0 sweep on lj in the fast mode).
- Aggregation: the product aggregates in RAM by member order; the lab's bucket aggregation was faster in RAM on Friendster (74.8 s against 100.1 s total, level-0 aggregation 16.2 s against 28.5 s; `bench/results/ooc-leiden/20261125T174959Z-b61036e59740.jsonl` and `…20261125T160906Z-e501e2cf5727.jsonl`) and was dropped without an A/B (REPORT § 3.1 D-06).
- The hierarchy writer builds every quotient again from the parent maps: 0.48× and 0.53× of Leiden's time on lj and orkut (PR #268).
- Weighted Leiden rounds each real weight on every visit: all-1.0 weights took 1.2–1.3× the unweighted run (orkut, 8 threads, 3 interleaved rounds; web-google 1.2×; review of PR #294).
- Production practice: Mt-KaHyPar and DetJet measure the cost of determinism phase by phase (krause-2025-detjet § 7); GVE-Leiden reports per-phase times.
- Swap prevention, which the schedule of {{#f3-02-leiden-schedule}} needs on road graphs, cancels useful moves on graphs with little structure: graph500-22 loses about 1% of modularity at one iteration on every seed (FINDINGS § F3-02). Orkut at three iterations is 0.0022 lower on average over 14 seeds; the cause is not measured (swap prevention, the blocks, or neither). twitter-sym has only 3 seeds and no 3-iteration run.
- Two choices of that schedule are not validated: `BLOCKS_PER_ROUND` = 32 (a block holds at most 1/32 of an average sub-round's entries) and the wake-up of the neighbours of a move that swap prevention then cancels. Deterministic Leiden costs 3.0× of the fast mode on roadNet-CA and europe-osm, 1.07–1.42× on web-google, lj, orkut, twitter-sym and graph500-22 (same section).

**Design.** Profile first, then change.
1. **Phase profile** of deterministic and fast Leiden at 1, 4 and 16 threads on lj, orkut, roadNet-CA and web-google: per level, time in decide, barrier wait and commit per sub-round, refinement, aggregation, and sweeps per level (`coherence.md` G9). r3 E1 gives the first profile of today's rule; this one is of the schedule built by {{#f3-02-leiden-schedule}}.
2. **Aggregation A/B (D-06).** Member order against bucket aggregation in RAM, interleaved, lj, orkut and Friendster. If bucket is not slower, it becomes the only aggregation in every regime and member order is deleted; otherwise the record says why two stay.
3. **The writer reuses the driver's quotients** when the run has one iteration and no prolongation.
4. **Weights rounded once** into a per-entry column at level 0 (budgeted) against rounding per visit; interleaved A/B.
5. **Arms for the algorithmic cost**, each kept only if it gives a time gain and does not lower Q beyond the seed spread (7 seeds, hash checked at 1, 4, 16 threads): small levels and regions sequential below a constant entry count; the afterburner filter (Jet, pLouvain; for Leiden a hypothesis), also as a replacement of swap prevention where it keeps the road graphs' quality and recovers graph500-22's; `BLOCKS_PER_ROUND` at 8, 32 and 128 on orkut and roadNet-CA; no wake-up for cancelled moves, on roadNet-CA in RAM and out of core (sweeps, bytes); orkut and twitter-sym at three iterations with 14 seeds, swap prevention on and off, to place orkut's loss; prefix-doubling sub-rounds at level 0 (krause-2025-detjet § 6). Skip an arm that the schedule chosen in {{#f3-02-leiden-schedule}} already covers.
6. **The per-run fixed cost** of the edge-map framework, together with the frontier primitive of F0 if it has landed.

**Decisions.** Each arm that stays changes hashes once and is recorded in an amendment of ADR 0015 with its A/B; the heavy-vertex rule and θ go into the ADR that defines the modes ({{#f3-03-quality-mode}}). A constant an arm adds (an entry count below which a level runs sequentially, `BLOCKS_PER_ROUND`) is accepted only where the result is flat across the validation matrix, else it comes from counts. No time is a bar: every claim is an interleaved ratio.

**Lane.** Community, block 5 (`docs/ROADMAP.md`, "F3's and F4's lanes"), with what {{#f3-03-quality-mode}} and {{#m4-13-relative-tolerance}} chose: `everygraph-community`; step 6 needs the `edge-map` lock (F2's Kernels lane): a box for that lane, filed in the pull request body, not built here. The phase profile and the official table are runs of the long-run queue and of the window.

**Acceptance criteria**
- [ ] The phase profile is in FINDINGS with its result file.
- [ ] Each step above is closed by an interleaved A/B (ratio and graphs stated) or written down with its cause and a follow-up issue.
- [ ] The official table of deterministic against fast Leiden that FINDINGS § M1-04 assigns to this issue (`79446ebc88b2:bench/specs/det-leiden.toml`, never run): det ÷ fast at 1, 4 and 16 threads on lj, orkut, twitter-sym and Friendster, idle machine, result file (2026-12-06)
- [ ] The heavy-vertex rule of the fast mode (FINDINGS § M1-03: vertices with k_u > θ·2m visited by one thread after the parallel sweep, θ = 0.001), shipped with no measured cost and no ADR: its cost measured on lj, orkut and Friendster, θ at 0.01 and 0.001, and on a non-social graph; the rule and θ written into the ADR that defines the modes (2026-12-06)
- [ ] The official window ({{#f3-99-close}}) records production Leiden against GVE-Leiden, NetworKit ParallelLeiden and PLM like for like (threads, precision, iterations), and every gap is in the F3 report with its cause.
- [ ] Deterministic refinement: the share of rejected proposals per level on lj, orkut and roadNet-CA is in FINDINGS; a two-phase accept is tried as an arm and kept only if it gains time and does not lower Q beyond the seed spread, with the hash checked at 1, 4 and 16 threads (from m1-04)

**Depends on** {{#f3-02-leiden-schedule}}, {{#m4-05-quality-gates}}
