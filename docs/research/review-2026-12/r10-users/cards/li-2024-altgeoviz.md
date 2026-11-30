---
id: li-2024-altgeoviz
title: "AltGeoViz: Facilitating Accessible Geovisualization"
authors: Chu Li, Rock Yuren Pang, Ather Sharif, Arnavi Chheda-Kothary, Jeffrey Heer, Jon E. Froehlich
year: 2024
venue: IEEE VIS 2024 short paper (2024 IEEE Visualization and Visual Analytics (VIS), pp. 61-65)
doi: 10.1109/VIS55277.2024.00020
arxiv: 2406.13853
record: crossref:10.1109/VIS55277.2024.00020
fulltext: https://arxiv.org/pdf/2406.13853 (v3, 9 Dec 2024)
local: /home/tux/graphlab/papers/r10-users/2024-chu-altgeoviz.pdf sha256:bf400ff299d0ad9f7b45edf41e4df4e4c7981d8be51dd401f6e61bb03cd17603
code: https://github.com/makeabilitylab/altgeoviz (not read; licence not checked)
read: full
read_parts: [Abstract, §1-5, Table 1 (alt-text template), Table 2 (keys and announcements), Fig. 1-3 captions and images, references. Tables 1-2 read from the rendered PDF pages 2-3, because they are images. Supplementary material (participant table, task performance, Likert details) not read]
retrieved: 2026-11-30
area: r10-users
cites: [zong-2022-screenreader, sharif-2021-screenreader, sharif-2022-voxlens, elavsky-2023-datanavigator]
cited_by: []
---
**Problem and contract.** Interactive maps (choropleths) are closed to screen-reader
users; static alt text cannot follow pan and zoom. AltGeoViz generates a text summary of
the current viewport and updates it as the user pans and zooms with the keyboard. Scope:
choropleth maps of the 48 contiguous US states and 3,222 counties (§ 2.3), one numeric
variable per map.

**How it works.**
- Keys (Table 2): `m` enters the map; arrows pan by a fixed number of pixels; `+`/`-` zoom;
  `i` speaks the summary; `l` speaks the four corners of the view. The data unit switches
  from state to county with the zoom level (Fig. 1).
- What is spoken on each viewport change (Table 2, § 2.2): only the action and the new
  centre, then a hint: "Moved right, now centered on Missouri. Press i to hear more
  information"; for zoom, "Zoomed in, now at county level centered on ...". The full
  summary is on demand (`i`), not automatic. The design follows "overview first, detail on
  request" (§ 2.2).
- Summary template (Table 1): heading ("Map of [dataset] in [unit]"); boundary (the
  regions at the four corners); zoom level (what zoom in or out would show); spatial trend
  ("high in the [location]; low in the [location]"); extremum (highest and lowest unit
  with values); mean of the units in view.
- Spatial trend (§ 2.1, Fig. 2-3): split the smaller of the data bounding box and the
  viewport into a 3x3 grid; assign each polygon to the cell of its centroid; rank cells by
  mean value; report a group of 4, else 3, else 2 adjacent cells with consecutive top or
  bottom ranks as "top-right", "left", "diagonal" and so on; otherwise "no particular
  regions with high/low ...".
- Evaluation (§ 3): 5 screen-reader users recruited through mailing lists, remote over
  Zoom, own screen reader, one hour, a $30 gift card. Tutorial on population density;
  task on the share of transit commuters, three questions (the highest region; with pan
  and zoom, the highest county there and its value; the highest state and a comparison).
  Semi-structured interview and 7-point Likert items (usability, usefulness, mental
  load). Qualitative open coding by one researcher, themes checked by a second.

**Results, with their conditions.**
- Task completion: 4 of 5 participants (§ 4.1, RQ1). Times, errors and per-question
  results are only in the supplementary material (not read).
- Likert, 7 = most positive, n = 5 (§ 4.1, RQ2): easy to request data mean 7 (SD 0);
  understood the summaries mean 6.8 (SD 0.4); knew where they were on the map mean 6.4
  (SD 0.9). Mental demand mean 5 of 7 (SD 1.0) (§ 4.1, RQ4); the text says 7 is the most
  positive but also explains the 5 as high load from novelty, so the direction of this
  item is unclear.
- The main failure was navigation (§ 4.1): the participant who failed could not reach the
  wanted place; fixed-pixel panning often did not change the centred region, so several
  key presses produced no news. P1, P4 and P5 expected arrows to move between discrete
  regions, not to slide a window. Leaving the data area gave only "Currently out of
  bounds".
- Location awareness relied on prior knowledge of US geography (P1 warned it would be
  hard for unfamiliar regions, § 4.1).
- Requests (§ 4.2): search to jump to a named region (P3, P4, P5), a "back to home" key
  (P1), one-letter navigation (P2), a list of the units in the current view (P5), a data
  table beside the map (P1: "I want to just select the state of Kansas instead of having
  to arrow all the way around"), comparison of two regions (P2, P4).
- The authors conclude that navigation struggles likely come from mental models of linear
  web navigation, and that text search and data tables should be added (§ 5).

**Limits.** Authors: qualitative study, five users, a first prototype. Mine:
- n = 5, no comparison condition (no baseline such as a table or static alt text), no
  measured time or accuracy in the paper. "Previously infeasible" is the participants'
  report, not a measurement.
- Ceiling Likert ratings from five people who received a gift card and met the designers
  over Zoom: demand effects are likely.
- The map has meaningful geography and well-known names. The 3x3 "top-right" summary
  only means something because position on a US map means something.
- Small scale: at most 3,222 units, two levels (state, county).
- One researcher coded; no agreement statistic.

**Takeaways for Everygraph.**
1. Free pan and zoom with a viewport summary is a complement, not an alternative, to the
   ARIA tree of `plan/issues/m5-16-nonvisual-navigation.md`. The study's own failure mode
   (§ 4.1) and the users' requests (§ 4.2: search, home key, discrete moves between
   regions, a table of what is in view) are what m5-16 already plans as structural moves,
   Home to root, search landmarks and "children as a table". This is weak support (n = 5,
   one map) but it points the same way as zong-2022-screenreader.
2. Do not port the 3x3 spatial-trend summary. In Everygraph's map, position comes from a
   layout and "distance is not a measurement" (the caption strip, `design/preview/README.md`
   V12). "High in the top-right" would describe a layout artefact. The equivalent content
   is structural: the largest children, the strongest connection, "shown X of Y".
3. Worth adopting from Table 1 and 2: announce only a short delta on each move (where you
   are now, at which level) and give the full description on a key; say what zoom in or
   out would show ("zoom in to see the 12 sub-regions"). This matches m5-16's "level
   spoken only when it changes". Where: the description template of m5-16. Cost: low.
   Test: in the agent session, count how often a move produces an announcement with no
   new information; the target is zero.
4. If the viewer keeps a canvas pan for sighted users, a screen-reader user who pans
   should hear which region is now centred or focused, never a silent move. A synced
   highlight (m5-16) needs the reverse too: what the sighted helper zoomed to should be
   readable as the focused tree node.

**Safe claims and do-not-claim.**
- Safe: "In a qualitative study with 5 screen-reader users, keyboard pan and zoom with
  on-demand viewport summaries let 4 of 5 complete a choropleth exploration task; the main
  problems were navigation, and users asked for search, a home key and a table (Li et al.
  2024, § 4)."
- Do not claim: that viewport summaries are effective or efficient (no measures, no
  baseline); that the approach scales beyond two levels and 3,222 units; that it applies
  to abstract maps with no meaningful geography; that it supports or refutes the ARIA tree
  directly (not tested).

**Citation leads.** Zhao, Plaisant, Shneiderman, Lazar 2008 (iSonic, keyboard navigation
of a region hierarchy on a map, [35], already in leads); Sharif et al. ASSETS 2022 (geospatial
information extraction for screen-reader users, [26], already in leads); Thomas et al. 2008
Atlas.txt ([31]) and Thomas and Sripada 2008 ([30]) on data-to-text for geo-referenced data;
Fan et al. TACCESS 2023 (accessibility of 15 web geovisualizations, [8]); Stockman and
Metatla 2008 (screen readers and web cognition, [29]).

**Decision proposed.** monitor, with one adoption into m5-16's description template (short
delta per move, full description on request, say what zooming would reveal). Reject the
spatial-trend summary for Everygraph. Keep the ARIA tree as the primary route.
