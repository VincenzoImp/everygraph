---
title: Research: a capped local ego view, and an alluvial comparison of partitions
milestone: Research
labels: type:experiment, area:viewer, P2, risk:medium, size:M, later
---
**Goal.** Decide, with a measurement, whether two more views are worth building: a local node-link view of a node's neighbourhood, capped in size, beside the map; and an alluvial diagram that compares two partitions (two levels, two seeds, two resolutions or two time windows). This track may end with "not worth it".

**Context**
- The design review of 2026-11-30 placed both after 0.1, as research (`design/DECISIONS.md`, "Views beside the map that are not designed yet").
- Ego view: analysts often start from a known node and grow by relevance (chau-2011-apolo, n = 6 + 6; r10 § 2 "explore bottom-up", `docs/research/review-2026-12/r10-users/synthesis.md`). Node-link path reading fails above about 50–100 nodes (yoghourdjian-2021-scalability § 4.1, 22 participants), so the view needs a stated cap (r10 W8). The product form of a local view is {{#m9-16-local-topological-view}}; this track decides the cap and whether an ego view adds to the selection links the map already draws.
- Alluvial: comparing partitions is a gap (r10 § 2 "compare"; lee-2006-graphtasks § 5). Two partitions have no common map, so two separately laid-out maps must never be shown side by side; an alluvial of the contingency table is the explicit encoding (rosvall-2010-alluvial; gleicher-2011-comparison; r4 § 7 table of views, `r4-maps/synthesis.md`). The contingency table and the comparison scores are {{#m4-08-community-tools}}'s.
- No evidence yet for a geographic view or an edge-density raster; they are not part of this track.

**Design**
- Production practice first: Gephi's ego-network filter and Apolo for the ego view; the alluvial diagrams of MapEquation (Infomap) and of RAWGraphs for partitions.
- A lab prototype under `lab/` on lj and orkut, with the viewer preview as the host page:
  - ego view: a deterministic stress layout of the node, its neighbours and the links among them, at caps of 50, 100 and 200 nodes, ranked by link weight when the neighbourhood is larger; the map keeps the orientation, and brushing links both views;
  - alluvial: the top-k blocks of each partition, the rest folded into "other", flows by shared nodes, exact counts on hover, ordered to reduce crossings.
- Agent sessions under the protocol of {{#m5-06-viewer-ux}} on scripted tasks ("which neighbours of this node are linked to each other", "where does community X go at the other resolution"), with and without each view, recording task success, steps and errors as problem finders, never as a success rate.

**Acceptance criteria**
- [ ] A result file per view: the tasks, the sessions' outcomes with and without the view, the caps tried and where reading failed, and the cost (bytes fetched, draw time on the RTX 4090 and on software rendering).
- [ ] The same ego view and the same alluvial come out byte for byte on every run and thread count (test in the prototype).
- [ ] A written go or no-go for each view; a go opens a product issue (the ego view by amending {{#m9-16-local-topological-view}}) with a preview first, and a no-go leaves the prototype frozen under `lab/`.

**Depends on** {{#m4-08-community-tools}}, {{#m8-08-release}}

**Design reference.** Not designed yet. Any prototype view takes the style of `design/preview/style/viewer.html` and `data.html` (small charts, § 8; region colours, § 2); a go needs a preview under `design/preview/` and a `design/DECISIONS.md` row (CLAUDE.md § 8).
