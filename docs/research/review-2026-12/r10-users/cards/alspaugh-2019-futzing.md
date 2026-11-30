---
id: alspaugh-2019-futzing
title: "Futzing and moseying: interviews with professional data analysts on exploration practices"
authors: Sara Alspaugh, Nava Zokaei, Andrea Liu, Cindy Jin, Marti A. Hearst
year: 2019
venue: IEEE TVCG 25(1):22–31 (VAST 2018)
doi: 10.1109/TVCG.2018.2865040
record: openalex:W2904955348
fulltext: https://escholarship.org/uc/item/04g0z5gn (UC eScholarship, author version)
local: /home/tux/graphlab/papers/r10-users/2019-alspaugh-futzing.pdf sha256:e1aa04362cd675d7104dcddac415a68f4820fa1413ac9d84b2c152fb84dc5b2d
read: full
read_parts: [§1–8.3, Table 1, Fig. 1]
retrieved: 2026-11-30
area: r10-users
cites: [kandel-2012-enterprise, pirolli-2005-sensemaking]
cited_by: [li-2023-kgpractice]
---
**Problem and contract.** What "exploration" means to professional analysts, how it fits
the analysis process, and which tools serve it. Not about graphs.

**How it works.** 34 interviewed, 30 analysed (4 did no exploration); at least four years
of experience, mean 12.8; consulting 11, enterprise 8, startups 6, academia 3, regulators
2 (§1, Table 1); recruited through contacts and mailing lists, paid $25/h; interviews in
fall 2015, mean 1 h 40 min, two group sessions (4 and 6 people), transcribed (§3). Codebook
of 75 codes plus 82 tool codes; 8683 utterances; two coders plus a tie-breaker; Cohen's
kappa 0.91 before tie-breaking (§3.3). Counts are "explicitly mentioned", not prevalence.

**Results, with their conditions.** Out of 30:
- Exploration types (§4.2): looking for something interesting 12; checking understanding
  9; generating questions 5; demonstrating a tool 5. Opposed to undirected exploration 4.
- Exploration inside other phases (§4.4): understanding data semantics 21; how to ingest
  and integrate 19; profiling distributions 19; checking correctness 25; planning 16.
- Challenges (§5): exploration too time-consuming 9; lack of documentation and provenance
  18; figuring out data structure 18; data "versions" 18; data quantity 18; tracking the
  exploration process 18; dirty data 17; cluttered visualization of large data 4.
- Tools (§6): visualization to explore 28; interactive visualization explicitly yes 9, no
  7; programming 28 (dominant for 18); notebooks 13; homegrown automation 19; copy-paste
  scripts 12; visual analytics tools 14.
- Desires (§7): integrated tools 12; distrust of automatic insight tools 9; better
  provenance capture 4; one participant's top wish: highlight a region of a chart and
  recover the provenance of its points.
- Recommendations (§8.3): combine direct manipulation with code (notebooks), reusable
  modules for common workflows, easy import and export.

**Limits.** Convenience sample; 2015 interviews; counts of mentions only; one interviewer.
No graph or network analysts identified as such.

**Takeaways for Everygraph.**
- Recommendation 1 matches our notebook widget (m5-10) with `m.selection.nodes()` and
  `m.highlight()`: the "highlight a region, get its rows back" wish is exactly story 5.
  Evidence that m5-10 belongs in 0.1, and that selection → table must stay exact.
- 28/30 program: Python and CLI first is right; the viewer is not the only surface.
- Skepticism of automatic insight (9/30) argues against auto-generated "findings" in the
  map; captions that state facts are fine. Weighs against adopting NetworkNarratives-style
  auto tours as a default (li-2023-networknarratives).
- Provenance and tracking (18/30 each): our `.eg` provenance and determinism are level;
  the gap is a record of what the user did (a session or command log). The CLI could
  append each command and its result hash to a log beside the graph — cheap, but a new
  file in the user's directory; decide in m6-09 or not at all.
- Data quantity: "waiting … for even simple operations" causes context switches —
  supports plan card plus estimates (level).

**Safe claims and do-not-claim.** Safe: "28 of 30 professional analysts used
programming, and 18 named provenance and documentation as a main challenge (Alspaugh et
al. 2019)". Do not say analysts reject automation in general: 12 wanted recommenders that
balance control and tedium.

**Citation leads.** Kandogan et al. 2014; Kang and Stasko 2011 (intelligence analysts
in training); O'Day and Jeffries 1993; Wongsuphasawat et al. 2019 "Goals, process, and
challenges of exploratory data analysis".

**Decision proposed.** adopt (supports m5-10 in 0.1; keep automatic insights out of the
default map).
