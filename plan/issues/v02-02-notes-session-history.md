---
title: Notes, flags and session history on the map, kept in a side file
milestone: 0.2 · Queries and the live map
labels: type:feature, area:viewer, P2, risk:low, size:M, later
---
**Goal.** An analyst can annotate what they find (a note on a node or a region, a flag), come back to it in a later session, and replay the views they visited, without changing the graph or the map file.

**Context**
- REPORT § 9.3 puts "annotate and session history (r10 W1–W3)" in 0.2.
- r10 W1: Back and Forward as undo over view states, the map id in the URL (`heer-2008-collaborative`, Trrack's code). The viewer experience ({{#m5-06-viewer-ux}}) builds W1 inside one session.
- r10 W3: notes and flags in a side file keyed by stable ids (`li-2023-kgpractice` § 5; `bounegru-2017-narrating`). Region ids are stable ({{#m4-06-hierarchy-artifact}}); node ids are never reused (r9 R4).
- r10 W2, "copy the selection as code", is built in the 0.1 viewer by {{#m5-06-viewer-ux}}; this issue adds the session history around it.

**Design**
- Production practice: Trrack (provenance graph of view states), Observable and Kepler.gl (state in a file next to the data).
- A side file `<map>.notes.json` next to the `.egmap` (or chosen by the user): notes and flags keyed by stable node or region id and the map's graph identity, and the list of visited view states (selection clauses, display filters, camera) with times.
- The viewer reads and writes it in live mode; a static map can load one read-only.
- A note on an id the current map does not hold is kept and listed as "not on this map".
- Python reads the side file as an Arrow table.

**Acceptance criteria**
- [ ] Notes and flags survive a reload and a rebuild of the map from the same graph (Playwright test).
- [ ] The session history replays the visited views in order (Playwright test).
- [ ] A side file from another graph identity is refused with the reason (test).
- [ ] The side file validates against its JSON schema in `docs/spec/`.

**Depends on** {{#m5-06-viewer-ux}}, {{#m5-08-live-mode}}, {{#m8-08-release}}

**Design reference.** `design/preview/style/viewer.html`; a preview page for the notes panel first, recorded in `design/DECISIONS.md` (CLAUDE.md § 8).
