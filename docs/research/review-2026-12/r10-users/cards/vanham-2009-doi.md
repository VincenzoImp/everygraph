---
id: vanham-2009-doi
title: "\"Search, Show Context, Expand on Demand\": supporting large graph exploration with degree-of-interest"
authors: Frank van Ham, Adam Perer
year: 2009
venue: IEEE InfoVis 2009 (TVCG 15(6), 953–960)
doi: 10.1109/TVCG.2009.108
record: crossref:10.1109/tvcg.2009.108
fulltext: https://perer.org/papers/adamPerer-DOIGraphs-InfoVis2009.pdf (author copy)
local: /home/tux/graphlab/papers/r10-users/2009-vanham-doi.pdf sha256:d1a13b17b2c827892716d9ac3d5042cc205ac2af4e9dca89e265a5786cf6b3ad
read: full
read_parts: [abstract, §1–6, Fig. 1–5]
retrieved: 2026-11-30
area: r10-users
cites: [perer-2006-socialaction]
cited_by: [pienta-2015-sensemaking, nobre-2019-multivariate, chau-2011-apolo]
---
**Problem and contract.** Many analysts do not want the global structure of a large graph.
They hold one data point (a fraudulent account, a legal case) and want its relevant
context. A whole-graph overview may also be impossible to compute or ship to a client.
The paper proposes the model "search, show context, expand on demand" as an alternative to
"overview first, zoom and filter, details on demand".

**How it works.** A degree-of-interest (DOI) function on graphs:
`DOI(x | y, z) = α·APIdiff(x) + β·UIdiff(x, z) + γ·D(x, y)` (§3.1). API is a priori interest
(attributes, in-degree); UI is the user's search terms z (search score, facets); D is graph
distance from the focus y. API and UI are "diffused": a node takes the maximum of its own
value and δ times its best neighbour's value (0 ≤ δ < 1), so a greedy walk from the focus
can reach interesting nodes behind uninteresting ones (Fig. 1).
- Search: a text box and a table of hits, each hit with node properties and the size of
  its surrounding subgraph, so the user does not pick a singleton (§3.4.2).
- Show context: greedy best-first growth from the focus to at most S nodes, O(S log S)
  (§3.2). The client lays out only this subgraph (stress majorization).
- Expand on demand: a click adds the top N most interesting hidden neighbours; another
  click adds N more. Each node shows the exact number of its neighbours; fading stub edges
  show hidden links; the n < 5 most interesting expansion directions are highlighted
  (§3.3–3.4.2). Sliders change the α/β/γ weights.

**Results, with their conditions.** No user study. Evaluation is four usage scenarios by
the authors ("none of the authors are legal experts", §4) on US federal case law: over
300,000 documents and about 3.3 million citations; server on a 2.4 GHz dual-core laptop
with 4 GB RAM; about 5 min start-up, 1.2 GB RAM; about 15 s per search and UI recompute,
up to 3 s per subgraph (§4). One scenario: without DOI the two-hop neighbourhood of the
focus has 2,345 nodes and 2,847 edges (§4.1); with DOI a 25-node context was used in
another (§4.3). The authors call the evidence anecdotal and ask for long-term field
studies (§4, end).

**Limits.** No participants, no measures, no baseline. Interest weights are hand-tuned per
domain; hubs with thousands of citations still enter contexts and the authors cap API above
1,600 citations by hand (§5). Users lose orientation in the full space: only the local
context is shown (§5, "road signs" proposed). Looking for a specific link between two
known cases is hard because nodes come in by interest, not by request (§5).

**Takeaways for Everygraph.**
- The paper's design patterns already in Everygraph's approved viewer: exact counts next to
  what is hidden ("shown X of Y", m5-06), top-N strongest connections in the inspection
  panel, search with fly-to (m5-04, m5-06). Level, not ahead.
- Missing in Everygraph: (a) the hit list does not show the context size of each hit
  (degree or community size) before the user picks it; cheap in m5-04/m5-06 because the
  index already maps id → tree path, and degree is in the tiles. (b) No "expand this node
  by its N most relevant neighbours" in the viewer; m9-16 (local topological view) is the
  owner of this, and its scope does not yet say how neighbours are ranked or capped.
  A DOI-style rank (PageRank or degree as API, hop distance as D, search match as UI) with
  "N more" clicks is a concrete spec for m9-16. Cost: medium, after 0.1. Test: on lj,
  from one searched node, count clicks to reach a node that the analyst names in advance,
  with and without ranked expansion.
- Everygraph's top-down map answers the orientation problem the authors leave open (§5):
  the map is the "road sign". The combination (local expansion drawn over a fixed map)
  is what m9-16 proposes; this paper supports it but does not test it.

**Safe claims and do-not-claim.** Safe: "van Ham and Perer (2009) proposed search, show
context, expand on demand for graphs too large for an overview, and illustrated it on a
3.3-million-citation graph". Do not claim it showed that users perform better: there is no
user study.

**Citation leads.** Furnas 1986 (generalized fisheye); Heer and Card 2004 (DOITrees
revisited); TreePlus (Lee et al. 2006); Abello et al. modular DOI for dynamic networks;
Nobre, Streit, Lex 2019 Juniper (query-first, DOI, tree layout).

**Decision proposed.** experiment (after 0.1): use the DOI pattern as the expansion rule in
m9-16, and add context size to search hits in m5-06 now (small).
