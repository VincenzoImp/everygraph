---
title: BFS parents found during the traversal, not in a third pass
milestone: F2 · Engine on every machine
labels: type:feature, area:algorithms, P1, risk:medium, size:S, lab-evidence
---
**Goal.** BFS with parents returns the same deterministic parents as today without the extra pass over each reached node's list.

**Context**
- Official, orkut, 16 threads: BFS with parents 5.4× GAP (`bench/results/references/20261127T023349Z-2510b9c16c0a.jsonl`). BFS with parents takes about 4.3× of BFS without them (exploratory, `lab/m3-12-reference-runs/results/ab-bfs-parents-orkut.txt`, PR #250).
- The gap is not the price of determinism (review r2 T5, coherence § 2.5 row 32): GAP's bottom-up step already yields the smallest parent at depth d − 1 with sorted lists; only the top-down step races. A `fetch_min` on a packed (distance, parent) word in the top-down step keeps the unique answer. Toggle Tree's code (`breadth_first_search.h`) uses this design; it confirms the design, not a speed.
- Our rule: the parent is the smallest node one hop closer (`docs/api-sketch.md` § 2.12). Code: `crates/everygraph-kernels/src/traversal.rs`.
- Experiment r2 P2 (proposed): lab copy, orkut and roadNet-CA, interleaved A/B, parents bit-identical.

**Design.** GAP and GBBS find parents inside the traversal. Ours adds only the minimum rule:
- top-down: one atomic minimum on a packed 8-byte (distance, parent) word per hit;
- bottom-up: scan the in-list in order and stop at the first neighbour at depth d − 1 (it is the smallest);
- remove the third pass. Build on the frontier primitive of the F0 rework.

**Acceptance criteria**
- [x] The road-graph gap is recorded with its cause and closed or filed: on europe-osm BFS took 4.9 s per source against GAP's 0.41 s (PR #529, exploratory, loaded machine).
- [x] Parents bit-identical to today's kernel on the oracle corpus, on orkut and on roadNet-CA, at 1, 3, 16 threads and on every source (determinism grid, {{#m3-11-determinism-ci}}).
- [x] An interleaved A/B against today's kernel and against GAP's BFS on orkut and roadNet-CA at 16 threads, time and entries examined, recorded in the pull request; the remaining gap to GAP has its cause written down. Not met when this issue closed: the A/B against GAP and the cause are an arm of {{#f2-05-kernel-gaps}} (2026-12-06). — moved to {{#f2-05-kernel-gaps}} (audit of 2026-12-07)
- [x] The registry entry's counted work drops the third pass.

**Depends on** {{#f1-01-engine-registry}}, {{#f1-03-node-array}}, {{#f0-05-frontier-primitive}}
