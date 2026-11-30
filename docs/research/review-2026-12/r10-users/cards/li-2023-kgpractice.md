---
id: li-2023-kgpractice
title: "Knowledge graphs in practice: characterizing their users, challenges, and visualization opportunities"
authors: Harry Li, Gabriel Appleby, Camelia Daniela Brumar, Remco Chang, Ashley Suh
year: 2023
venue: IEEE TVCG 30(1):584–594, 2024 (VIS 2023)
doi: 10.1109/TVCG.2023.3326904
record: arxiv:2304.01311
fulltext: https://arxiv.org/pdf/2304.01311 (v4, author's version)
local: /home/tux/graphlab/papers/human-factors/2023-li-kg-in-practice.pdf sha256:fb2c285301d0efa85d09d43d8046841f533c213a57c0b0f28bad61f5ec53eff0
read: full
read_parts: [§1–6, Table 1, Table 2, Fig. 2–3; §7 limitations skimmed]
retrieved: 2026-11-30
area: r10-users
cites: [alspaugh-2019-futzing, kandel-2012-enterprise, lee-2006-graphtasks]
cited_by: [behrisch-2026-graphpolaris]
---
**Problem and contract.** Who uses knowledge graphs, what they do with them, what fails,
and what visualization could add. Interview study.

**How it works.** 19 practitioners, 8 organisations, recruited from the authors' contacts;
P1–P10 are from one FFRDC, P12/P15/P16 from one company (§3.1). Interviews of about one
hour, 18/19 by video; 15/19 recorded; three focus groups (§3.2). Slides with questions
and a walk-through of three KG tools. Thematic analysis by the two interviewers; code
counts reported only as "how many participants" (§3.3). Sample size by thematic saturation.

**Results, with their conditions.** All counts are out of 19, self-selected:
- Personas (§4.1, Fig. 2): Builders 12/19, Analysts 17/19, Consumers only 2/19.
- Scale (§4.2): thousands of nodes 8/19, millions 7/19, billions 4/19.
- Use cases: data catalogue 5/19, path discovery 9/19, with AI/ML 15/19.
- Tools: Neo4j/Cypher 7, RDF/SPARQL 6, NetworkX 4; for visualization Neo4j Bloom 7,
  Gephi 5, NetworkX 4, Cytoscape 4; 6/19 used none (§4.4).
- Challenges (§5): data quality 15/19 (missing, wrong, obsolete, duplicate entities);
  entity ambiguity 9/19; of the 9 doing path discovery, 4 have "chokepoint" nodes that
  flood path results; querying 11/19; lack of interim query results (P4: a 15-minute
  query that returns nothing); P16 wants to flag invalid associations so the flag
  survives rebuilds.
- Node-link diagrams used by 18/19; used by 9/12 Builders as "sanity checks"; 12/19 say
  they cannot be read by end users at scale; 9/19 call them "hairballs"; P12's users
  preferred a table to a custom graph GUI (§5.4).
- Wanted (§6): graph-abstracted views; "knowledge cards" per entity (5 participants use
  something similar); drill-down from a point of interest; collapse/expand regions;
  switch graph view ↔ table view keeping context; timelines of change; stable "static
  maps" to project data on, since force layouts change every load (§6.6, P12).

**Limits.** Consumers nearly absent (2/19), so claims about end users are second-hand.
Half the sample from one organisation. Counts come from collaborative coding without
agreement statistics. KGs are typed, attribute-rich graphs; transfer to plain edge lists
(our transfers example) is partial.

**Takeaways for Everygraph.** Map of their needs onto our surfaces:
- Chokepoints → our `path` with "avoid hubs" (V10) already answers it; cite in docs.
- Interim results → plan card, progress, `truncated` partial results (`docs/api-sketch.md`
  § 2.5) are level. Nothing to add.
- Knowledge cards → the inspection panel (V5). Their template adds temporal facts (first
  and last activity) and data sources: V5 already asks whether to add first/last activity;
  this card supports yes when a time column exists (m5-06).
- Graph ↔ table with context → `m.selection.nodes()` gives the table in Python; the
  viewer has no table view of a region's members. A "members as a table" panel (sorted,
  paged, exact) is also challenge 2 of the earlier review (non-visual route). One feature,
  two reasons; m5-06 or m5-16.
- Stable layout across loads → D14 determinism plus fixed layout across time windows (V11)
  are level, and a reason to keep both.
- Flags that survive rebuilds (P16) → no annotation surface exists; notes keyed by stable
  node id and region id (m4-06) would survive a rebuild only for node notes, since region
  ids change when the graph changes. Record as a lead for an annotation issue, not now.
- Duplicate entities, entity resolution → no surface; out of scope for an engine, but
  `ingest` could report suspected duplicate ids (case or whitespace variants) cheaply.
Cheapest test: replay P12's case — give 3 agent sessions (m5-06 protocol) a region and
ask for its top 10 members with the panel only, then with a table view.

**Safe claims and do-not-claim.** Safe: "in 19 interviews, 12 said node-link diagrams are
unreadable for end users at scale (Li et al. 2023)". Do not say "users prefer tables": one
team's report (P12) plus the authors' interpretation, with 2 Consumers in the sample.

**Citation leads.** Lissandrini et al. 2022 position paper on KG exploration; Dagstuhl
22031 report on graph databases and network visualization; Husain et al. multi-scale
biomedical KG; GraphPolaris (2026), which builds on this study (card written).

**Decision proposed.** adopt (table view of region members; first/last activity in the
panel when time exists); monitor annotation demand.
