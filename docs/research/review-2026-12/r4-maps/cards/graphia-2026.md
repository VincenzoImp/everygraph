---
id: graphia-2026
title: "Graphia: transforms and visualisations as a pipeline (user guide)"
authors: Tim Angus, Tom Freeman (Graphia)
year: 2026
venue: software (documentation)
doi: none
record: https://graphia.app/userguide.html
fulltext: https://graphia.app/guide/section3/2_transforms.html ; …/3_visualisations.html ; …/section5/1_webassembly.html ; https://github.com/graphia-app/graphia README
local: none
code: https://github.com/graphia-app/graphia (GPL-3.0; not cloned)
read: secondary
read_parts: [README features; user guide pages Transforms, Visualisations, WebAssembly (opening sections)]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: []
---
**Problem and contract.** A desktop (Qt, C++) visual analytics tool for "millions of data
points and relationships" (README; vendor claim), with clustering (Louvain, MCL), metrics
(PageRank, betweenness, eccentricity), filters, correlation graphs and enrichment.

**How it works.** *Transforms* are an ordered list shown on the graph view: filters,
clustering, edge reduction, metrics or structural changes; "transforms are applied top
down … the result of this process is what is ultimately displayed"; the order can be
changed by drag, and transforms can be pinned (Transforms page). *Visualisations* map an
attribute to colour, size or text (and text colour/size); a clustering transform adds a
colour visualisation automatically (Visualisations page). The WebAssembly build is
"broadly functionally equivalent", with a 2 GB memory limit and fewer compute resources;
it opens a file given by URL (WebAssembly page).

**Results.** None read.

**Limits.** In-memory desktop tool; scale claims unverified.

**Takeaways for Everygraph.**
- *An analysis is an ordered, editable pipeline of transforms plus a list of attribute →
  channel mappings, saved with the document.* This is the "session document" our design
  lacks (visual.txt G4): view definitions (our filters) + results (our cached results) +
  layers (our colour mappings) + selection, tied to the graph's identity. Where: a new
  issue beside #75/#113 (project files). Cost: a small JSON schema; the engine already
  stores views by definition and results with provenance.
- *Results become layers automatically* (clustering → colour). Our equivalent: a
  community result offers "colour by" at once.
- *WASM tier with a 2 GB cap* is a precedent for our D22 browser tier: state the cap in
  the UI.

**Safe claims and do-not-claim.** Safe: the pipeline and mapping concepts (user guide).
Do not cite "millions" as measured.

**Citation leads.** Freeman et al. papers on Graphia/BioLayout Express3D (Edinburgh);
Gephi's filter tree; Cytoscape styles.

**Decision proposed.** adopt the session-document idea (transforms + mappings + state)
as a proposed issue.
