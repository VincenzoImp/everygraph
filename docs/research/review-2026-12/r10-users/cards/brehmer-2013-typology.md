---
id: brehmer-2013-typology
title: A multi-level typology of abstract visualization tasks
authors: Matthew Brehmer, Tamara Munzner
year: 2013
venue: IEEE TVCG 19(12):2376–2385 (InfoVis 2013)
doi: 10.1109/TVCG.2013.124
record: openalex:W2073800769
fulltext: https://www.cs.ubc.ca/labs/imager/tr/2013/MultiLevelTaskTypology/brehmer_infovis13-corrections.pdf (author copy with typo corrections; the plain pre-print PDF did not parse with pdftotext)
local: /home/tux/graphlab/papers/r10-users/2013-brehmer-typology.pdf sha256:97ad84ab5a5b8b2e30db6f4e521d34c9c936e2f6711170e62d45f5f811a033f9
read: full
read_parts: [§1–7, Fig. 1–3; Table 1 read only in part (term mapping to prior work)]
retrieved: 2026-11-30
area: r10-users
cites: [amar-2005-lowlevel, lee-2006-graphtasks, pirolli-2005-sensemaking, kandel-2012-enterprise]
cited_by: [pretorius-2014-mvntasks, saket-2014-grouptasks]
---
**Problem and contract.** Low-level task lists say how, high-level models say why, and
nothing links them (§1–2). The paper proposes a typology that describes any task by why,
how and what, and chains tasks by their inputs and outputs. It is a conceptual synthesis
of about 30 classification systems and 20 other works (§5). No user data.

**How it works.** (Fig. 1, §3.)
- Why: consume (present, discover, enjoy) or produce. Search, by whether target and
  location are known: lookup (both known), locate (target known), browse (location known),
  explore (neither). Query: identify (one target), compare (several), summarize (all).
- How (methods): encode; manipulate = select, navigate, arrange, change, filter,
  aggregate; introduce = annotate, import, derive, record.
- What: "bring your own what"; only inputs and outputs must be stated, so tasks chain
  (case study of the Overview document tool, Fig. 3: derive, then encode, then annotate
  clusters with tags as a produce task).

**Results, with their conditions.** None empirical. The authors state that "only the
descriptive aspect of the typology has been directly validated in this paper" (§6.1);
generative and evaluative power are future work. Collaboration is not covered (§6.1).
Table 1 shows that enjoy, and the middle levels of how, are rare in prior work.

**Limits.** No observed users; validation is by worked examples chosen by the authors.
Ends-means distinction rests on the analyst's judgement when coding. Not specific to
graphs or to scale.

**Takeaways for Everygraph.** The how methods are the most useful checklist for our
surfaces, and they show three gaps:
- Encode, select, navigate, change, filter, aggregate: covered (map; click and
  `m.selection`; zoom, breadcrumb, search fly-to; colour modes, Bubbles/Cells; time strip
  and `filter`/`window`; the hierarchy levels and `aggregate` regions).
- Import, derive: covered in Python and CLI (`eg.read`, ingest, story 6 joins, every
  algorithm), but a derived table reaches the viewer only as `m.highlight(nodes)` or as a
  colour by PageRank/degree/property (m5-06); "a table's other columns are not used in
  0.1" (`docs/api-sketch.md` § 3.8). Other r4 cards (heer-2012-interactivedynamics) reach
  the same "results as layers" gap.
- Arrange: none, by design (layout fixed; V11 keeps it fixed across time windows). Correct
  for a map; say so rather than add it.
- Record: URL state, PNG/SVG with caption (m5-06), `.egmap` export. No session history.
- Annotate: no surface anywhere in 0.1 (only m9-06 desktop app mentions annotations).
- Why-side: produce is served by tables and map files; present by the shared map and its
  caption; compare (several targets side by side) has no viewer surface — r4-maps owns
  comparison views, so this card only flags the gap.
- Search: lookup and locate = search box; browse = breadcrumb and siblings; explore = the
  overview map. All four are present, which is a strength worth stating in docs.
Where it goes: the coverage table in the synthesis; a possible m5 issue "notes on a
region or node, stored beside the map, exported with `reveal`" (cost medium; risk: notes
leak in shared maps, so they must obey "What a shared map reveals"). Cheapest test: code
the ten stories of `docs/api-sketch.md` § 1 with the typology and count which methods
never appear.

**Safe claims and do-not-claim.** Safe: using the typology as vocabulary and checklist. Do
not claim it shows which tasks users do or need; it has no user data.

**Citation leads.** Munzner 2014, Visualization Analysis and Design (the "what" part);
Schulz et al. 2013, design space of tasks (TVCG 19(12)); Heer and Shneiderman 2012 (in
r4-maps); Roth 2012 cartographic interaction primitives.

**Decision proposed.** adopt as the vocabulary for coverage; experiment with the
story-coding test.
