---
title: Coordinate precision of the map at the largest scales, before the format freezes
milestone: F4 · The map
labels: type:experiment, area:map, P0, risk:medium, size:S
---
**Goal.** Before `.egmap` 1.0 freezes, it is known up to which scale f32 coordinates in one global frame and `MAX_ZOOM` 16 separate the smallest discs of a map, and the spec either states that scale or changes the frame.

**Context.** `.egmap` 1.0 stores f32 coordinates in one global frame, with `MAX_ZOOM` 16 (`docs/spec/egmap.md` § 1). Each depth of nested discs keeps about 0.63–0.65 of its parent's area (`9f0476a5d069:lab/m1-07-layout-area/results/README.md`). On graphs of billions of nodes with deep hierarchies, leaf discs may fall below what f32 or zoom 16 can separate. The format freezes for 0.1, so this must be known first (owner's strategy discussion, 2026-11-26). The layout's artifact stores discs in their parent's frame ({{#m5-01-layout}}), so the answer changes only the map file and the tile builder.

**Design.** Production practice: web maps keep f64 world coordinates and send tile-local integers (Mapbox vector tiles: a 4096 grid per tile); deck.gl splits a coordinate into a high and a low f32 for precision at deep zooms. Arithmetic on hierarchies we already have; no new layout:
- from the map hierarchies of lj, orkut ({{#m4-07-map-hierarchy}}, PR #285) and Friendster ({{#m4-17-friendster-hierarchy}}): depth, smallest leaf radius, and smallest distance between sibling discs, in map units;
- extrapolate to 1, 4 and 10 B nodes with the measured fan-out and depth growth; state the extrapolation as such;
- compare with the f32 spacing near 1.0 and with one pixel at zoom 16;
- for each alternative (region-local frames, tile-local quantized coordinates): its cost in bytes per entity and what the viewer must compute.

**Decisions.** The result is a paragraph of `docs/spec/egmap.md` § 1 and of ADR 0018's amendment in {{#f4-01-egmap-freeze}}: either the f32 global frame and zoom 16 suffice up to a stated scale, with the refusal for a map beyond it, or the frame changes before the freeze. A change of frame is built by the Map lane in {{#f4-01-egmap-freeze}}'s block.

**Lane.** An experiment (`experimenter`, Opus medium; no crate): its runs read stored hierarchies under the host's memory limit; it changes no code. Its findings go to `docs/FINDINGS.md` through its pull request body.

**Acceptance criteria**
- [ ] Depth, smallest leaf radius and smallest sibling distance of the lj, orkut and Friendster map hierarchies, in map units, with the command and its output in the pull request
- [ ] The extrapolation to 1, 4 and 10 B nodes, labelled as an extrapolation, against the f32 spacing and one pixel at zoom 16
- [ ] The decision handed to {{#f4-01-egmap-freeze}}: the scale up to which the global f32 frame holds, or the frame that replaces it with its cost in bytes per entity

**Depends on** {{#m4-17-friendster-hierarchy}}
