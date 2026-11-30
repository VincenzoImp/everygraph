---
id: clustlibreville-2026
title: clust-libreville-rs — a parallel, seeded, deterministic Leiden (software)
authors: Ben Carrillo
year: 2026
venue: software (crates.io clust-libreville-rs 0.1.1; PyPI sc-cluster-libreville; Zenodo)
doi: 10.5281/zenodo.23516379
record: Zenodo DOI (README badge); not resolved through OpenAlex
fulltext: https://github.com/btraven00/clust-libreville-rs
local: /home/tux/graphlab/scratch/competitors/clust-libreville-rs (shallow clone)
code: https://github.com/btraven00/clust-libreville-rs @ f78346f9961398538e82b01178ed01a0f6b212fd (2026-11-28) (MIT)
read: code
read_parts: [README.md, docs/design.md l. 1–120, src/moving.rs l. 1–40 and 225–330, src/assess.rs l. 1–40, src/champ.rs l. 1–15]
retrieved: 2026-11-30
cites: [traag-2019-leiden, sahu-2024-gveleiden, gottesburen-2022-detmtkahypar, traag-2013-significant-scales]
cited_by: []
area: r3-communities
---
**Problem and contract.** Leiden (modularity, resolution γ) for single-cell kNN graphs
(10^4–10^6 vertices). "Same graph, same options, same seed: the same labels, at any
thread count; on the CPU, across machines by design (checked on x86_64 and aarch64)"
(design.md, "The guarantee"). In RAM only; no memory budget.

**How it works.**
- Local moving by **colour groups** (independent sets from a seeded greedy colouring,
  computed in parallel by Jones–Plassmann): decide in parallel against the frozen state,
  then apply in group order with a gain re-check (`Apply::Sequential`), or accept against
  frozen totals made pessimistic by earlier proposals with fixed-point prefix sums
  (`Apply::OrderFree`, after Mt-KaHyPar) (`src/moving.rs` l. 1–17, 239–330).
- Refinement parallel across communities, sequential inside each; exp by eight squarings
  for platform-independent draws. Every random choice a function of (seed, stream, step,
  vertex); every float sum in a fixed order.
- `assess.rs`: closed-form scores of a given partition from its block edge-count matrix,
  one pass over the edges: DC-SBM log-likelihood (BESTest statistic, Peel et al. 2017),
  **microcanonical DC-SBM description length** (Peixoto 2017) "so it ranks nested
  annotations", Traag significance, per-block **label surprise** under the configuration
  model (a Poisson tail, after Lancichinetti et al. 2010), neoSBM. `champ.rs`: CHAMP (Weir
  et al. 2017) picks the partition of a pool that is best at each γ.
- Thread tests at 1, 2, 3, 4, 8, 16 threads; fixtures reproduced on aarch64; CI on Linux
  x86_64 and macOS aarch64.

**Results, with their conditions.** README: within 1.5× of GVE-Leiden's time; on par up
to 100k cells, 1.25–1.45× at 1M (1 and 8 threads, medians of 5, their machine). Not run here.

**Limits.** Pre-release (0.1.1); kNN graphs of degree 10–30; colour classes scatter over
the id space, so the schedule has today's I/O shape out of core; no budget; colouring is a
serial-order computation reproduced in parallel.

**Takeaways for Everygraph.**
- **Our novelty claim needs narrowing.** The earlier reviews said nobody publishes a Leiden
  with refinement bit-identical for any thread count and platform. This crate claims exactly
  that, with tests, under MIT, in Rust, since November 2026. What stays ours: identity
  across sources and memory budgets, out of core, at 10^9 edges (sota-communities § 5 must
  be revised). Where: README/DESIGN claims, r6-systems matrix.
- **The cheap answer to Q3 is in `assess.rs`:** per-level description length and per-block
  label surprise need only the block edge-count matrix, which our hierarchy store already
  writes as each level's quotient. Cost: O(quotient entries) per level. Where: m4-07, m4-16,
  m4-05. Test: E5 in `synthesis.md`.
- A same-machine A/B (ours vs this crate, lj and orkut, 16 threads) belongs to the
  experiments step.

**Safe claims and do-not-claim.** Safe: "an MIT Rust Leiden claims thread- and
platform-independent labels (clust-libreville-rs 0.1.1, docs/design.md)". Do not claim it is
slower or worse than ours: not run. Do not keep the claim "no deterministic parallel Leiden
exists".

**Citation leads.** leiden-rs 0.8.1 (MIT/Apache-2.0, its colouring skeleton); CHAMP (Weir et
al. 2017); Peel et al. 2017 (BESTest, neoSBM); Peixoto 2017 (microcanonical SBM);
Lancichinetti et al. 2010 (C-score); PyGenStability (NVI scores).

**Decision proposed.** monitor as a competitor (r6-systems); adopt the closed-form
assessment scores (experiment E5); reject colouring for the out-of-core path.
