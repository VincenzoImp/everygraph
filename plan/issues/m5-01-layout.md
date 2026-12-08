---
title: Layout engine: hierarchy-constrained, deterministic, parallel, under a budget
milestone: F4 · The map
labels: type:feature, area:map, P0, risk:medium, size:L, lab-evidence, later
---
**Goal.** Production layout of the map tree: positions and discs for every region and node, stored as a derived artifact, byte-identical at any thread count and budget, built under a budget on graphs whose adjacency does not fit in RAM.

**Context.**
- Chosen by the lab: nested disc packing (`9f0476a5d069:lab/m1-07-layout-area/results/README.md`; power-diagram cells lost on cost and local quality; ADR 0017). Siblings placed by stress on the parent's quotient graph, then packed (ADR 0017 amendment, {{#m1-18-layout-baseline}}; `9f0476a5d069:lab/e-map/gmap/src/stress.rs`): it raised NP₁ and NP@10 on lj and orkut, brought orkut's Spearman (layout against hop distance) from 0.03 to 0.33, cost about 1.8× the force solve's CPU, and was byte-identical at 3 and 8 threads on lj (`9f0476a5d069:lab/m1-18-layout-baseline/results/README.md`, `ab_lj.jsonl`). An external-neighbour pull gave no gain (m1-07).
- "Disc packing with compaction" was a candidate of m1-07 that was never run (audit `issues.md`, #21).
- The lab layout on Friendster: killed under 16 GiB with the graph in the heap; with it memory-mapped it fit (3.7 GiB anonymous) but took 405.1 s against 69.6 s with 56 GiB and re-read 733 GB with default readahead (`bench/results/tracer/20261125T122609Z-3e764d115d86.jsonl` rows 18–19, 22–23). A parent with 18.7 M children (plain Louvain) killed it at 56 GiB (rows 17, 20–21); the map tree's hard child bound ({{#m4-07-map-hierarchy}}) prevents that input.
- The cost is `O(m·D + Σk²)` with bounded fan-out; the lab's serial apply pass scaled 6–7× at 32 threads.
- Map order: node ids never change (r9 R4); the members of a region are found through `order.map` (F2, built by {{#f4-03-egmap-code-to-spec}}), not by renumbering the graph (`coherence.md` § 3.7).

**Design.** Production practice: bounded tile builders keep each stage as a stored, resumable artifact (planetiler, tippecanoe; r4 § 1.4).
- Input: the map tree and its sibling graph (`docs/spec/eg-communities.md` § 6). Upper levels are laid out from the hierarchy's quotient graphs, never from the full adjacency.
- Read in hierarchy order: sort members per parent once (an external sort with runs sized from the budget), then every depth is one sequential pass. Inside finest communities above a size threshold, place nodes along a space-filling curve of their sub-order (Muelder–Ma 2008) instead of a force solve; the threshold comes from an A/B on lj (edge ratio inside giant communities, curve against force) and is accepted only where flat across the validation matrix.
- Hot set by budget (r4 § 1.3): positions (about 0.5 GB f32 on Friendster) and region discs stay resident; the largest communities' adjacency stays resident with the budget left, as a holder of the layout itself; the rest is read through the sealed source in the read mode the plan gives ({{#f1-04-source-seal}}). The fraction follows the budget, never a switch. The layout needs the read modes only, not the stream's resident share.
- Parallel by subtree; deterministic by construction: fixed iteration order, no thread-dependent float merges, angles and jitter through `everygraph_core::math` and `everygraph_core::rng`, so native and wasm32 give the same bytes.
- Leaf placement: a few force iterations for small communities, deterministic neighbour-guided packing for large ones; the labelled subdivisions of {{#m4-11-labelled-binning}} are drawn as given, never invented.
- Arm: disc packing with compaction (m1-07's unrun candidate), kept only if ADR 0017's measures improve.
- Stable under small changes where possible (seeded from parent positions).
- A registry-style counted work for the planner: state bytes per node and per region, sort scratch, passes per depth.

**Acceptance criteria**
- [ ] ADR 0017's four measures (NP@10 per quotient level, ground-truth 10-NN agreement, Spearman, length of edges between top regions) on lj, orkut, roadNet-CA and web-google, compared with DRGraph and with the lab's `hcls` row (`9f0476a5d069:lab/m1-18-layout-baseline/results/table.md`); each gap recorded.
- [ ] Byte-identical coordinates at 1, 4 and 16 threads and at two budgets.
- [ ] Friendster under a budget below the lab's need, cold, under `systemd-run --user --scope -p MemoryMax=… -p MemorySwapMax=0`: completes; time, peak and bytes read recorded against the lab's 405.1 s and 733 GB. Below the smallest feasible budget the build is refused with that budget named.
- [ ] Thread scaling from 1 to 16 threads recorded on orkut (interleaved).
- [ ] The layout draws the labelled regions of {{#m4-11-labelled-binning}} instead of deriving its own groups (moved from {{#m4-11-labelled-binning}}, 2026-12-06)
- [ ] Disc packing with compaction is tried as an arm against the stress placement, on the measures of ADR 0017 (from m1-07)

**Depends on** {{#m4-07-map-hierarchy}}, {{#m4-11-labelled-binning}}, {{#f1-04-source-seal}}, {{#f4-03-egmap-code-to-spec}}

**Design reference (decided 2026-11-25, `design/DECISIONS.md`).** Bubbles (nested discs) are the approved default map style; "cells" stays a possible second view and is not required for 0.1 (`design/preview/style/viewer.html`, `data.html` § 4–5).
