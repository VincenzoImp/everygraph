---
id: elavsky-2023-datanavigator
title: "Data Navigator: An Accessibility-Centered Data Navigation Toolkit"
authors: Frank Elavsky, Lucas Nadolskis, Dominik Moritz
year: 2023
venue: IEEE VIS 2023, IEEE TVCG (Crossref record: 2023, early-access pages 1-11)
doi: 10.1109/TVCG.2023.3327393
arxiv: 2308.08475
record: crossref:10.1109/tvcg.2023.3327393
fulltext: https://arxiv.org/pdf/2308.08475 (the arXiv version; the published TVCG text was not compared)
local: /home/tux/graphlab/papers/human-factors/2023-elavsky-data-navigator.pdf sha256:ccd9cf2daf293d052c3ef5fc534b1b4fac24d0704c065bf09a3dc9b0ec064cfe
read: full
read_parts: [Abstract, §1-5, Fig. 1-12 captions]
retrieved: 2026-11-30
area: r10-users
cites: [zong-2022-screenreader, thompson-2023-chartreader]
cited_by: []
---
**Problem and contract.** Toolkits give either no navigable structure (canvas, raster) or a
list/tree over SVG with ARIA, and only for screen readers. The paper builds a toolkit whose
navigation structure is a graph, decoupled from the rendering, with input from any device.
It is a technical contribution; it has no user study (§5).

**How it works.** Three parts (§3).
- Structure: nodes with edges; each edge has id, source, target and navigation rules. Source
  or target may be a function, so one generic edge (for example "go back to the previous node",
  "exit the chart") serves every node (§3.1.3, Fig. 4-5). A graph avoids the repetition a tree
  needs for cross-links, such as US states with their neighbouring states (§3.1.2, Fig. 3).
- Input: navigation rules are named commands ("left", "up", "parent"), so keys, swipes,
  speech, typed text or gesture recognition can call them; users can remap keys (§3.2).
- Rendering: focusable elements are rendered on demand. "Data Navigator only renders the node
  that is about to be focused by the user and after it is focused, the previously focused node
  is deleted from memory" (§3.3.3). The focus indicator is drawn by the developer, over the
  chart or beside it (§3.3.2). Nodes can be any HTML element, including links to a table
  outside the structure (Fig. 7).
Case examples (§4): (1) a PNG Highcharts stacked bar chart with hand-traced geometry, two
intersecting trees (contests and teams), arrows within a level, Enter to go down, Backspace or
a letter key to go up; no automatic conformance failures in WAVE. (2) An adapter from a
Vega-Lite view (canvas or SVG) that rebuilds Vega-Lite's SVG navigation and adds a group node
to skip marks. (3) A short co-design (about 12 hours of preparation, 1 hour of design, 2 hours
of building) with the blind co-author for two Penrose math diagrams; Enter drills in,
Escape/Backspace goes up, left/right move between siblings and do not wrap (§4.3.2).

**Results, with their conditions.** Only performance: on scatter plots of 406 and 20,300
points, Data Navigator adds about 0.45 to 1.5 ms of initialization, and the Vega-Lite extraction
adds about 4.8 to 8.5 ms, against about 1,800 ms (SVG) and 700 ms (canvas) for Vega-Lite itself
(§4.2.1). No measure of usability, accuracy or screen-reader behaviour.

**Limits.** No user evaluation, stated by the authors as the critical next step (§5). The
co-design involved one co-author. The on-demand rendering of a single focused node is asserted
as efficient; the paper does not test how screen readers behave when only one element exists
(for example, whether browse mode, "3 of N" counts, or list navigation still work). The arXiv
text was read; the published version was not compared. Code was not read (the GitHub API did
not return the repository record during this session).

**Takeaways for Everygraph.**
1. m5-16 says "renders only the focused region and its siblings into the DOM (Data
   Navigator)". Data Navigator renders only the focused node, not its siblings. Rendering the
   siblings (at most 64 under D16) is Everygraph's own variant. It is a reasonable one: 64 DOM
   elements are cheap, and siblings in the DOM let the screen reader count them ("3 of 64")
   and let browse mode list them. Record it as Everygraph's choice, not as Data Navigator's
   finding.
2. The graph-not-tree argument matters for Everygraph: regions have links to other regions
   (the strongest connection). A "follow strongest link" move from region to region is a
   cross-edge that a pure tree cannot express without repetition (§3.1.2). Add it to m5-16 as a
   targeted move (cost small; it already exists as data).
3. Decoupled input: Everygraph's keyboard model (`design/DECISIONS.md`, "The map's keyboard
   model") should bind named commands, so remapping (WCAG 2.1.4) and an agent driver use the same
   layer. Cost small.
4. Library choice: Data Navigator could be used instead of custom code if its licence fits
   (not verified here); the custom layer is small for a tree with 64 siblings. Alternative:
   write it directly on the WAI-ARIA tree pattern. Cheapest test: a 1-day spike of each on the
   preview, judged by the accessibility tree in Playwright.

**Safe claims and do-not-claim.**
- Safe: "Data Navigator shows that a navigation structure can be decoupled from a canvas
  rendering and that on-demand focus rendering adds about a millisecond on charts of 20,300
  points (§4.2.1)."
- Do not claim that Data Navigator was tested with users, that its approach "suits a canvas with
  millions of marks" as an evidenced result (that is an extrapolation from 20,300 points and
  from a structure size, not a mark count), or that it renders siblings.

**Citation leads.** Olli (Blanco et al. 2022); Chartability (Elavsky, Bennett, Moritz,
EuroVis 2022, 50 criteria); Visa Chart Components; Highcharts accessibility module; Jung et al.
order of information; Kim et al. 2023 screen-reader users' questions to charts; Elavsky
"Skeleton" (arXiv 2607.14579, authoring of non-visual experiences, found in search).

**Decision proposed.** adopt the decoupling and the named-command input layer; experiment with
the library vs a small custom ARIA tree; correct the m5-16 attribution (siblings are
Everygraph's choice).
