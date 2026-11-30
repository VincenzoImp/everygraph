---
id: batch-2018-visgap
title: The interactive visualization gap in initial exploratory data analysis
authors: Andrea Batch, Niklas Elmqvist
year: 2018
venue: IEEE VAST 2017 (TVCG 24(1), 278–287)
doi: 10.1109/TVCG.2017.2743990
record: crossref:10.1109/tvcg.2017.2743990
fulltext: https://www.cs.au.dk/~elm/pdf/visgap.pdf (author copy, marked "Submitted to IEEE VAST 2017"; may differ from the published version)
local: /home/tux/graphlab/papers/r10-users/2018-batch-visgap.pdf sha256:b26d135f18ed489fd0af508341d3cb325130ba363b68b244232d5b53866bb590
read: full
read_parts: [abstract, §1–7, Table 1, Fig. 1–4, appendix (interview questions)]
retrieved: 2026-11-30
area: r10-users
cites: [kandel-2012-enterprise]
cited_by: []
---
**Problem and contract.** Data scientists use interactive visualization mostly at the end,
to communicate. Why is it absent from initial exploration, and what would bring it in? Not
graph-specific.

**How it works.** Contextual inquiry with a twist: 8 data scientists and economists from US
federal agencies (5 men, 3 women, age 26–50, 4–20 years experience; self-selected), in
their own workplace and tools, about 2 hours each: interview (10–15 min); one hour to
answer one of four open questions with public data of their choice; sketching of helpful
visualizations (20–30 min); final interview. Visualization was never mentioned in
recruitment or introduction, to avoid priming (§4.3). Open coding of recordings and notes.

**Results, with their conditions.**
- Time in the one-hour task (Table 1): discovery 37 min (of which about 22 min reading
  reference material and 15.25 min searching metadata for the data), ETL 9 min,
  exploration 14 min. Static charts made by 50.0%, 0.0% and 62.5% of participants in these
  stages. Nobody used interactive visualization (§5.2).
- Tools: 1 used Python, 3 R in RStudio, 5 Excel; nobody used a visualization tool outside
  their analysis environment; every participant looked at the data as a table; the two
  most experienced used no visualization at all (§5.2.1).
- Sketches: most participants saw a table as the most helpful aid; all drew search bars
  or drop-downs for finding data; only one drew an interactive element (a tooltip) (§5.3).
- Reasons for not visualizing: no time (5 of 8), numbers more precise, not needed for
  simple data (5 of 8). One participant said the exception is data that is structurally
  complex, "representing networks", or spatial (§5.4.3).
- Recommendations (§6.3): build visualization inside the environments analysts already use,
  with their syntax (one-line calls); make it a first-class step whose interactive actions
  can be exported to the next step; augment tables rather than invent new idioms.

**Limits.** n = 8, one employer type (US federal), self-selected; the authors chose the
questions, so the one-hour task overweights data discovery; one hour is short for
exploration; single coder implied, no reliability reported; the text read is the submitted
version. Not about graphs: only one participant had used a network library (SNAP, §5.1.3).

**Takeaways for Everygraph.**
- Supports, as a requirement from outside the graph field, three choices Everygraph already
  made: the map is a notebook object (`m = g.map()`), selections come back as tables
  (`m.selection.nodes()`), and results print as tables first. Level, arguably ahead of the
  graph tools in this area (Gephi and Cytoscape are separate applications).
- The "export the interactive action" requirement maps to URL state (m5-06) and
  `m.selection`; a gap is that the viewer state cannot be read back into Python as a
  value (which region, which zoom, which colour mode) except through `selection`. A
  `m.view` with the URL fields would close it. Cost: small; owner m5-10 (widget).
- One-line calls with familiar syntax: matches api-sketch choices (methods, short names).
  No change.

**Safe claims and do-not-claim.** Safe: "in a contextual inquiry with 8 federal data
analysts, none used interactive visualization during initial exploration; all looked at
tables (Batch and Elmqvist 2018)". Do not claim it says anything about graph analysts:
almost no graph work was observed.

**Citation leads.** Kandel et al. 2012 (archetypes); Alspaugh et al. 2019 (futzing,
already carded); Wongsuphasawat et al. 2019 "Goals, process, and challenges of EDA";
Ruddle et al. 2023 data profiling; Wootton 2024 MIT thesis "Charting EDA" (citer).

**Decision proposed.** adopt as supporting evidence for the notebook-first design; add a
readable view state (`m.view`) to m5-10 as a small item.
