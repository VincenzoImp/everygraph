---
title: Layout engine: hierarchy-constrained, deterministic, parallel, under a budget
milestone: F4 · The map
labels: type:feature, area:map, P0, risk:medium, size:L, lab-evidence
---
**Goal.** Production layout of the map tree: positions and discs for every region and node, stored as a result of the graph file, byte-identical at any thread count and budget, built under a budget on graphs whose adjacency does not fit in RAM.

**Context.**
- Chosen by the lab: nested disc packing (`9f0476a5d069:lab/m1-07-layout-area/results/README.md`; power-diagram cells lost on cost and local quality; ADR 0017). Siblings placed by stress on the parent's quotient graph, then packed (ADR 0017 amendment, {{#m1-18-layout-baseline}}; `9f0476a5d069:lab/e-map/gmap/src/stress.rs`): it raised NP₁ and NP@10 on lj and orkut, brought orkut's Spearman (layout against hop distance) from 0.03 to 0.33, cost about 1.8× the force solve's CPU, and was byte-identical at 3 and 8 threads on lj (`9f0476a5d069:lab/m1-18-layout-baseline/results/README.md`, `ab_lj.jsonl`). An external-neighbour pull gave no gain (m1-07).
- "Disc packing with compaction" was a candidate of m1-07 that was never run (audit `issues.md`, #21).
- The lab layout on Friendster: killed under 16 GiB with the graph in the heap; with it memory-mapped it fit (3.7 GiB anonymous) but took 405.1 s against 69.6 s with 56 GiB and re-read 733 GB with default readahead (`bench/results/tracer/20261125T122609Z-3e764d115d86.jsonl` rows 18–19, 22–23). A parent with 18.7 M children (plain Louvain) killed it at 56 GiB (rows 17, 20–21); the map tree's hard child bound ({{#m4-07-map-hierarchy}}) prevents that input.
- The cost is `O(m·D + Σk²)` with bounded fan-out; the lab's serial apply pass scaled 6–7× at 32 threads.
- Map order: node ids never change (r9 R4); the members of a region are found through the order of the tree (the `order.map` of the map file, F2, {{#f4-03-egmap-code-to-spec}}), not by renumbering the graph (`coherence.md` § 3.7).
- No layout found at this scale is bounded in memory: SNAP-tFDP holds the doubled edge list (29.48 GB peak on Friendster), Uncharted's runs one Spark task per community with all its edges (r4 § 1.1).

**Design.** Production practice: bounded tile builders keep each stage as a stored, resumable artifact (planetiler, tippecanoe; r4 § 1.4); scene graphs and map projections store positions in a local frame and derive the global one.
- Input: the map tree and its sibling graph (`docs/spec/eg-communities.md` § 6). Upper levels are laid out from the sibling graph, never from the full adjacency.
- **The artifact** is the result `results/layout/<key>` of the graph file, keyed by the map tree's key, the layout's parameters and the seed (ADR 0033): for every region and every node, its disc (centre and radius) **in its parent's frame**, so that precision does not fall with depth and a region's subtree can be laid out, stored and checked alone. The global frame of the map file is derived from it in one top-down pass by the tile builder; whether that frame holds at the largest scales is {{#m5-17-coordinate-precision}}'s question, and its answer changes the tile builder, not this artifact. Its layout on disk is `docs/spec/eg-layout.md`.
- Read in hierarchy order: sort members per parent once (an external sort with runs sized from the budget), then every depth is one sequential pass. Inside finest communities above a size threshold, place nodes along a space-filling curve of their sub-order (Muelder–Ma 2008) instead of a force solve; the threshold comes from an A/B on lj (edge ratio inside giant communities, curve against force) and is accepted only where flat across the validation matrix, else it is a count of the region (its members against the budget's share).
- Hot set by budget (r4 § 1.3): the discs stay resident; the largest communities' adjacency stays resident with the budget left, as a holder of the layout itself; the rest is read through the sealed source in the read mode the plan gives ({{#f1-04-source-seal}}). The fraction follows the budget, never a switch. The layout needs the read modes only, not the stream's resident share.
- Parallel by subtree; deterministic by construction: fixed iteration order, no thread-dependent float merges, angles and jitter through `everygraph_core::math` and `everygraph_core::rng`, so native and wasm32 give the same bytes.
- Leaf placement: a few force iterations for small communities, deterministic neighbour-guided packing for large ones; the labelled subdivisions of {{#m4-11-labelled-binning}} are drawn as given, never invented.
- Arm: disc packing with compaction (m1-07's unrun candidate), kept only if ADR 0017's measures improve.
- Stable under small changes where possible (seeded from parent positions).
- An operation of the registry (ADR 0032; `CONTRIBUTING.md`, "Adding an algorithm"): one entry in `everygraph-map` with its parameters, its schema, its counted work (state bytes per node and per region, sort scratch, passes per depth) and its run, in the crate's `operations()`. The line that gives the entries to the engine, and the command line and Python, are {{#f4-04-map-entry-points}}'s; until then the tests and the acceptance runs call the entry through the crate's test harness and an example. If the entry type cannot declare a result with parts over nodes and regions, that is a box of {{#f2-70-exposure-findings}}, and this lane hands over (`docs/WORKER.md` § 7).
- A stop keeps what is committed and leaves the graph file unchanged (`docs/ux-contract.md` § 5.1, C-2: the `layout` phase is committed as a stored result when it ends).

**Decisions.** ADR 0017 is amended: the stored artifact (parent-frame discs, its key and version), the compaction arm's result, the curve threshold with its matrix run or the count that replaces it, and the measures on the product layout. `docs/spec/eg-layout.md` is new (the `eg-format` lock by that path); it stays unfrozen until the `.eg` freeze ({{#m2-36-format-freeze}}). What {{#f2-26-architecture-review}} decides on layouts as artifacts and external coordinates is applied by the lane that holds the crate then; the parent-frame artifact with its own key is chosen so that a second layout of the same tree is a second key, not a format change.

**Lane.** Map, block 2 (`docs/ROADMAP.md`, "F3's and F4's lanes"): `everygraph-map`; the `eg-format` lock by the path `docs/spec/eg-layout.md`. After {{#f4-03-egmap-code-to-spec}} (block 1) and {{#m4-07-map-hierarchy}} (Community lane). Its lab arms (curve against force, compaction against stress) run in the long-run queue first.

**Acceptance criteria**
- [ ] The geometry is checked by an independent reader of the artifact (the oracle's Python): every child's disc lies inside its parent's, no two siblings' discs overlap, every node lies in its leaf's disc, on every oracle graph and on lj; `verify --deep` checks the same, and a seeded overlap is caught
- [ ] ADR 0017's four measures (NP@10 per quotient level, ground-truth 10-NN agreement, Spearman, length of edges between top regions) on lj, orkut, roadNet-CA and web-google, compared with DRGraph and with the lab's `hcls` row (`9f0476a5d069:lab/m1-18-layout-baseline/results/table.md`); each gap recorded.
- [ ] Byte-identical artifact at 1, 4 and 16 threads and at two budgets, and natively against wasm32 on the oracle graphs.
- [ ] Friendster under a budget below the lab's need, cold, under `systemd-run --user --scope -p MemoryMax=… -p MemorySwapMax=0`: completes; time, peak and bytes read recorded against the lab's 405.1 s and 733 GB (the command handed back for the official window). Below the smallest feasible budget the build is refused with that budget named, and at that budget it runs.
- [ ] The plan's peak is not below the measured peak (the ledger's and, on Linux, the cgroup's) on lj, orkut, roadNet-CA and the hub-heavy graph of {{#m4-07-map-hierarchy}}
- [ ] Thread scaling from 1 to 16 threads recorded on orkut (interleaved).
- [ ] The layout draws the labelled regions of {{#m4-11-labelled-binning}} instead of deriving its own groups (moved from {{#m4-11-labelled-binning}}, 2026-12-06)
- [ ] Disc packing with compaction is tried as an arm against the stress placement, on the measures of ADR 0017 (from m1-07)
- [ ] The curve threshold is flat on the validation matrix, or it is a count of the region and the budget; the pull request names the matrix run
- [ ] A stop during the layout leaves the graph file as it was, and a second run gives the same bytes as an uninterrupted one (the interruption test hook, `docs/ux-contract.md` § 8)
- [ ] `tools/mutants.sh file` on the layout's files: no missed mutant left unexplained
- [ ] Tier-2 review (a kernel, a stored result, memory accounting)

**Depends on** {{#m4-07-map-hierarchy}}, {{#m4-11-labelled-binning}}, {{#f1-04-source-seal}}, {{#f4-03-egmap-code-to-spec}}

**Design reference (decided 2026-11-25, `design/DECISIONS.md`).** Bubbles (nested discs) are the approved default map style; "cells" stays a possible second view and is not required for 0.1 (`design/preview/style/viewer.html`, `data.html` § 4–5).
