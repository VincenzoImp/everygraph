---
id: stolper-2014-pva
title: "Progressive Visual Analytics: User-Driven Visual Exploration of In-Progress Analytics"
authors: Charles D. Stolper, Adam Perer, David Gotz
year: 2014
venue: IEEE TVCG 20(12):1653–1662 (VAST 2014)
doi: 10.1109/TVCG.2014.2346574
record: crossref doi:10.1109/TVCG.2014.2346574
fulltext: owner download (IEEE Xplore, 2026-11-30)
local: /home/tux/graphlab/papers/r4-maps/2014-stolper-pva.pdf sha256:1cbded39cb55a0eefd317e5d80eff130ea17bd4fb4349c4e880fbc46c080067e
code: none
read: full
read_parts: [§1–§7, Table 1, Figs. 1–8]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: [angelini-2018-pvareview, fekete-2016-progressive]
---
**Problem and contract.** Avoid "compute, wait, visualize": show partial results of a long
analytic while it runs and let the user steer it. A *progressive* analytic gives partial
results in the same form as the final ones, improving over time; a *user-driven* one
accepts input while it runs (§4.1).

**How it works.**
- Seven design goals (§4.3): analytics give increasingly meaningful partial results (1),
  let users focus on (2) and ignore (3) subspaces; views minimize distraction by not
  changing too much (4), cue where new results are (5), refresh on demand (6), and offer a
  way to steer (7).
- Progressive Insights: SPAM sequential-pattern mining changed from depth-first to
  breadth-first, so short frequent patterns come first and a queue allows priority and
  pruning (§5.2).
- List view: new results are not inserted; purple marks show where they would go and how
  many; a mini-map shows pending results; refresh is the user's choice (§5.3). Scatterplot:
  demoted top-n items shrink and turn hollow instead of vanishing, a Clear button removes
  them; a density heatmap shows all results (§5.4). Tree view: a "?" icon for unexplored
  branches; clicking it prioritizes that branch; prune and hide (§5.5).
- Parameter changes push a new run on a run stack; "resume previous" restores a paused
  run without loss (§5.6).

**Results.** One 2-month case study with one medical informatician, 87,000 patients;
runs of up to 30 minutes; "many of the insights emerged while only partial results were
available" (§6). No controlled measure.

**Limits.** n = 1, the authors' own system; no time or accuracy numbers.

**Takeaways for Everygraph** (r4 synthesis § 5).
- Our partial results are exact prefixes (committed community levels, tiles of zooms 0–k),
  so the risk Stolper manages is not wrong values but **changing views**. Adopt three of
  its view rules for the viewer and notebook cards: (a) new results do not move what the
  user is looking at; (b) a cue says that newer results exist and where; (c) the user
  refreshes. A partial `.egmap` that gains deeper zooms is the case.
- Breadth-first order is the reason early results are representative; our top-down
  builds already have it (coarse levels first).
- A run stack ("resume previous") fits restartable runs with provenance; after 0.1.
- Where: ux-contract rule for partial results (§ 5's proposal gains (a)–(c)). Cost: small.
  Test: X7-like desk test with one story of a map that deepens while open.

**Safe claims and do-not-claim.** Safe: "Stolper et al. propose design goals for
progressive views: cue new results and refresh on demand (§4.3)". Do not claim measured
benefit; the evidence is one case study.

**Citation leads.** Hetzler et al. 2005 (dynamic visualization criteria); Fisher et al.
2012 (sampleAction).

**Decision proposed.** adopt (a)–(c) into the partial-results rule; defer the run stack.
