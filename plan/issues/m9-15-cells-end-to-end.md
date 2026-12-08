---
title: Power-diagram cells against nested discs, measured end to end
milestone: Research
labels: type:experiment, area:map, P2, risk:low, size:M, later
---
**Goal.** Decide whether a "cells" map mode is worth its code, from the whole pipeline, not the layout alone. This track may end with "not worth it".

**Context**
- m1-07 kept nested discs (`9f0476a5d069:lab/m1-07-layout-area/results/README.md`): cells cost 2.4–2.9× the layout time and lowered local metrics, but gave 8–11× fewer tiles and a 3.1–3.4× smaller tile set. Only the layout was timed.
- For very large graphs, static export, hosting and phones, the whole pipeline may favour cells.
- The reason the decisions record gives against cells (V2) is being corrected (r10 M2).

**Design**
- With the production tile builder ({{#m5-03-tile-builder}}): layout, tiles, artifact size, first view and a scripted viewer session, discs against cells, on lj, orkut and Friendster, interleaved.

**Acceptance criteria**
- [ ] Result files with each phase's time and bytes for both modes on the three graphs.
- [ ] A go/no-go note; if go, a product issue.

**Depends on** {{#m5-03-tile-builder}}, {{#m8-08-release}}
