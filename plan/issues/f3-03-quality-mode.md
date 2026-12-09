---
title: Leiden quality mode and default iterations, decided by measurement
milestone: F3 · Communities and hierarchy
labels: type:experiment, area:community, P1, risk:medium, size:M
---
**Goal.** Decide, from interleaved A/B runs on the six graph families, what the default run and the quality mode of `g.communities()` do: iterations, prolongation, refinement rule and when disconnected communities are split. Then build that definition and nothing else.

**Context.**
- These experiments were planned in m4-01 (closed by PR #232) and sent to the "M4 window", which no longer exists. No open issue owned them (REPORT § 3.1 D-10, D-11, D-23 class).
- Prolongation (a local-moving pass on each finer level after projecting back) is the largest cheap lever in two independent works: +0.0127 Q for +29% time in pLouvain (gilbert-2026-pleiden Table II), and PLMR "generally" improves PLM (staudt-2016-plm Fig. 6c). It exists as `Arms::prolong` (feature `arms`), off by default (`crates/everygraph-community/src/leiden.rs`; r3 T15).
- Greedy refinement beat randomized refinement in time and modularity in GVE-Leiden at one iteration (sahu-2024-gveleiden Figs. 1–2), but forfeits Leiden's asymptotic guarantees (Traag et al. 2019). Keep greedy as the default; a seeded randomized merge (Traag's θ, drawn from `everygraph_core::rng`) is the quality-mode candidate (r3 T16).
- Friendster has never run at 3 iterations or to convergence; our one-iteration results are Q 0.6038–0.6055 (lab, FINDINGS § M1-02).
- Seed variance: deterministic Q varies 2–3× more from seed to seed than fast varies from run to run (sd 0.007–0.009 on orkut; m1-04 finding 7). A difference smaller than the seed spread is no difference.
- Production practice: igraph and leidenalg expose `n_iterations` (negative = to convergence); NetworKit's ParallelLeiden and PLM expose refinement and iterations; GVE-Leiden uses greedy refinement.

**Design.** One interleaved A/B harness run per graph, in the deterministic mode and the schedule of {{#f3-02-leiden-schedule}}, hash checked at 1, 4 and 16 threads:
- iterations 1, 2, 3 and to convergence;
- prolongation on and off, at 1 iteration and against 3 iterations;
- greedy against seeded randomized refinement at 3 and 10 iterations;
- splitting disconnected communities every pass against last.
Graphs: the six families of {{#m1-10-graph-families}} (social, web, road, bipartite, weighted, directed) plus Friendster under `systemd-run --user --scope -p MemoryMax=… -p MemorySwapMax=0`, limit stated. 7 seeds each; Q (deterministic metric), sweeps, time as interleaved ratios.

Rule: a variant becomes part of the default only if it raises Q beyond the seed spread on most families and lowers it on none beyond the spread; the quality mode takes the variants that raise Q at any time cost, with the time ratio stated. A change of the default iterations goes through an ADR (`design/DECISIONS.md`, 2026-11-25).

**Decisions.** The default run and the quality mode are an amendment of ADR 0015 (or a new ADR, "The modes of Leiden", if the heavy-vertex rule of {{#m4-12-performance-pass}} lands with it). A change of the default iterations, or a new parameter a user types, is a row of `design/DECISIONS.md` first (the row of 2026-11-25, "Default number of Leiden iterations", waits for this measurement); a new parameter name needs a preview.

**Lane.** An experiment (`experimenter`, Opus high: it decides a default) in the long-run queue, after {{#m4-05-quality-gates}}; the definition it chooses, and the deletion of the unused options, are built by the Community lane's block 5 (`docs/ROADMAP.md`, "F3's and F4's lanes").

**Acceptance criteria**
- [ ] The A/B table is in FINDINGS, with the result file and the seed spread per graph.
- [ ] The default run and the quality mode are defined in the ADR (0015 amendment or a new ADR) and in the registry entry's parameters ({{#f3-01-leiden-registry}}).
- [ ] Unused options are deleted (`Options` holds only what a mode uses).
- [ ] ADR 0015's order check on the six families: block-permuted visiting order against id order, Q against the seed spread and time; ADR 0015 amended if block order does not beat id order beyond the spread on a family, or costs more time than its quality gains (moved from {{#f1-12-close}}, which ADR 0015 named and which holds no such check; 2026-12-06)
- [ ] Quality of both modes compared like for like with GVE-Leiden, NetworKit ParallelLeiden and PLM, and igraph Leiden on this host, same graph and preprocessing, through the references of {{#m4-05-quality-gates}}; each gap is recorded, not gated.
- [ ] Deterministic local moving lets several nodes of one sub-round join one community at once with no move back, so it can end below the singletons (a star of 10 nodes at γ = 1.834: −0.5158 against −0.5095; PR #778): measure how often on the corpus and try a move to an empty community or a check of the joint gain

**Depends on** {{#f3-02-leiden-schedule}}, {{#m4-05-quality-gates}}, {{#m1-10-graph-families}}

**Design reference.** `docs/api-sketch.md` (`g.communities()`, the quality mode as a parameter); `design/DECISIONS.md` 2026-11-25 (repeatable results by default, fast mode labelled).
