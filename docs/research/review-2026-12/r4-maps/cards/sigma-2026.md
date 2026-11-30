---
id: sigma-2026
title: "sigma.js 4 with graphology; Gephi Lite"
authors: Alexis Jacomy, Guillaume Plique, Benoît Simard (sigma.js); Gephi contributors (Gephi Lite)
year: 2026
venue: software
doi: none
record: GitHub jacomyal/sigma.js; GitHub gephi/gephi-lite
fulltext: https://github.com/jacomyal/sigma.js ; https://github.com/gephi/gephi-lite
local: none
code: https://github.com/jacomyal/sigma.js @ fe51921feb6ea2f601b18364e004295ec5b3af9a (MIT); Gephi Lite README only (GPL-3.0)
read: code
read_parts: [sigma packages/sigma/src/sigma.ts lines 180–340 (reducers); packages/ list; Gephi Lite README.md (whole)]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: []
---
**Problem and contract.** sigma.js renders a graphology graph with WebGL; Gephi Lite is a
browser version of Gephi built on both.

**How it works.** Rendering state is applied through **reducers**: `nodeReducer(node,
data) → displayData` and `edgeReducer` are called for each element at render time
(sigma.ts lines 183, 312, 339), so highlight, selection and filters are functions of app
state, not mutations of the graph. Packages include layers over Leaflet and MapLibre and
a GPU ForceAtlas2. Gephi Lite (README) ships `@gephi/gephi-lite-broadcast`, "helpers to
control a Gephi Lite instance in another tab or frame".

**Results.** None read.

**Limits.** The whole graph lives in graphology in the page.

**Takeaways for Everygraph.**
- *Reducers = selection and filters as pure functions over app state.* The same
  separation suits our viewer: tiles are immutable; a frame is drawn from (tiles,
  selection clauses, display filter, colour layer). It keeps the URL state and the
  Python state the only sources of truth.
- *Control from another window* (Gephi Lite broadcast) is the shape of our "Python →
  viewer" channel in the static mode without a server (postMessage), for #76 outside
  Jupyter.

**Safe claims and do-not-claim.** Safe: reducer design (code). Do not claim sigma scales
to our map sizes.

**Citation leads.** graphology-layout-forceatlas2; Gephi (desktop) filters and
appearance; Retina (sigma-based sharing tool).

**Decision proposed.** adopt the reducer pattern in the viewer design; reject the library
for the map (no tiles), keep it as a candidate for a small local view (#312).
