---
id: zong-2022-screenreader
title: Rich Screen Reader Experiences for Accessible Data Visualization
authors: Jonathan Zong, Crystal Lee, Alan Lundgard, JiWoong Jang, Daniel Hajas, Arvind Satyanarayan
year: 2022
venue: EuroVis 2022 (Computer Graphics Forum 41(3):15-27)
doi: 10.1111/cgf.14519
record: openalex:W4280523692
fulltext: https://arxiv.org/pdf/2205.04917
local: /home/tux/graphlab/papers/human-factors/2022-zong-rich-screen-reader.pdf sha256:a3757ef6edd7f52b22b829455202b3d4f45d4774e048b504ab5d17f9aab47b5c
read: full
read_parts: [Abstract, §1-6, Table 1, Fig. 1-2 captions, reference list]
retrieved: 2026-11-30
area: r10-users
cites: [sharif-2021-screenreader, lundgard-2022-fourlevel, chundury-2022-sensory]
cited_by: [elavsky-2023-datanavigator, zhao-2024-tada]
---
**Problem and contract.** Alt text and a data table are the usual screen-reader access to a
chart. Alt text gives only the author's takeaway; a table forces a row-by-row read. The paper
asks what richer screen-reader experiences look like and proposes three design dimensions:
structure (form and entities), navigation (structural, spatial, targeted) and description
(content, composition, verbosity). Scope: speech output of desktop screen readers (JAWS, NVDA,
VoiceOver) on web charts made with Vega-Lite. Sonification, braille and touch are out of scope
(§6.2).

**How it works.** Six months of co-design with one blind co-author (Hajas), weekly one-hour
meetings, 15 prototypes (§3). Prototypes are trees: root = chart, then encodings (axes, legend,
x-y grid), then intervals or categories, leaves = data points (§3.1, Fig. 1a). Implementation
detail that matters: "As deeply nested structures and dynamic content are not well-supported by
ARIA, we implemented our designs as in-memory data structures. Event listeners update the user's
position in the structure on keypress, and write text descriptions to an ARIA-Live region" (§4).
So the prototypes are not ARIA `tree` widgets. Keys: arrows move up/down a level and between
siblings; Shift+Left/Right is a lateral move to the same place in the next facet; WASD is a
spatial move in the x-y grid; dropdown menus give targeted jumps (§4, §5.1). The position in the
tree drives a Vega-Lite selection that highlights the attended points for sighted viewers (§4).

Evaluation (§5): 13 blind and low-vision participants, 90-minute Zoom sessions, Cooperative
Usability Testing (guide and logger roles, then a joint interpretation phase). Recruited via
the authors' contacts and Twitter, $50 each. 7 totally blind, 4 light perception, 2 low vision;
7 Windows (3 JAWS, 4 NVDA), 6 Mac VoiceOver. Three prototypes in a fixed order, not
counterbalanced: TABLE (Cars data, 393 rows), MULTI-VIEW (barley trellis, structural plus
lateral plus WASD), TARGET (penguins scatterplot, plus targeted dropdowns). Six Likert items.

**Results, with their conditions.**
- Table 1, ease of learning: TABLE median 4 (mean 4.15), MULTI-VIEW 3 (2.69), TARGET 3 (3.15).
  Friedman chi2(2, N=13) = 15.05, p < 0.01, Kendall's W = 0.58; Nemenyi: MULTI-VIEW harder than
  TABLE (p < 0.01), TARGET not different (§5.2).
- No other item differed significantly and none had a large effect (§5.2). Perceived usefulness
  median 4 for all three (means 4.15, 4.00, 4.15). Browse/explore was low for all: medians 2, 2,
  3 (Table 1).
- Qualitative (§5.3): every participant named tables as their main access route; tables are
  "familiar, tedious, but necessary"; participants read at most 20-30 rows. Eight wanted filter
  and sort. Prior experience with tactile graphics or programming made trees easier; two
  participants (P8, P10) struggled with non-tabular forms. Participants oriented by "edges" and
  corners and wanted a known origin to return to (Home/End, §3.2).
- Description design findings come from the co-designer, not from the study: say the level
  only when it changes, not on lateral moves (§3.3, Composition); order matters (context first
  vs datum first depends on task); verbosity should be controllable; "a house with many smaller
  rooms with doors is better than ... one big room" (§3.2, bounded spaces).
- Preferences for verbosity, speed and order "varied widely among our study participants in
  ways that did not correlate with education level or experience with data" (§6.1).
- §6.1 also says: "alt text and data tables provide a good baseline ... visualization authors
  should consider adopting our design dimensions ... only after these initial pieces are in
  place."

**Limits.** n = 13, one session each, fixed order (learning and fatigue confounded with the
prototype), Likert only, no task accuracy or time measured. The three prototypes differ in
dataset as well as design, so no contrast isolates a design factor. Small charts (hundreds of
points), no networks, no hierarchy deeper than about four levels, no zoom. The design
dimensions rest mainly on one co-designer. Low-vision users had different needs (magnifier plus
verbose written text, in-situ tooltips; §6.2) that were not tested.

**Takeaways for Everygraph.**
1. m5-16 structure layer (issue `plan/issues/m5-16-nonvisual-navigation.md`). The paper supports
   a tree with structural moves, a known origin (Home), bounded "rooms", level announced only on
   change, and a highlight synced to the canvas. These are design guidance from co-design, not
   tested effects. The paper does not support "ARIA tree with `aria-setsize`/`aria-posinset`" as
   such: its prototypes avoid the ARIA tree role and speak through a live region. Both routes are
   open; the plan should pick one knowingly. An ARIA `tree` gets native "3 of 64" announcements
   and screen-reader browse mode; a live region gives full control of wording and verbosity but
   depends on live-region timing, which varies across screen readers. Cheapest falsifiable test:
   build both on lj, drive NVDA (Windows runner) or at least the Chromium accessibility tree in
   Playwright, and check what is announced on each key.
2. m5-16 description template: add a verbosity setting (at least terse vs verbose) and a fixed
   order rule (context first or value first, user choice). The paper's §6.1 finding that
   preferences vary widely is the reason. Cost: small. Risk: more settings to test.
3. m5-16 "children as a table": supported (§5.3). Add sort, because 8/13 asked for sort and
   filter, and because a table of up to 64 rows is still long to read.
4. Targeted navigation (search, breadcrumb as landmarks): supported as a design idea; TARGET was
   not significantly better than TABLE on any item.
5. Do not use "alt text plus a table fails" as the motivation. The paper itself calls them "a good
   baseline" (§6.1); the 211%/61% figure is cited second-hand from Sharif et al. 2021 (§2) and
   must be checked there (see sharif-2021-screenreader).

**Safe claims and do-not-claim.**
- Safe: "Zong et al. propose structure, navigation and description as design dimensions and
  report that 13 BLV participants rated tree prototypes as useful as a table (median 4/5), found
  them harder to learn, and still wanted tables."
- Safe: "Their prototypes speak through an ARIA live region and highlight the focused data for
  sighted viewers."
- Do not claim that trees beat tables, that the design is "validated", or that it scales to
  networks or millions of nodes. Do not claim the paper shows alt text plus tables "fail".

**Citation leads.** Olli (Blanco, Zong, Satyanarayan, VIS 2022 short, the toolkit form of this
work); Umwelt (Zong et al. CHI 2024, 10.1145/3613904.3641996, adds sonification and editing);
Kim, Joshi et al. "Accessible visualization: design space" (KJRK21, information granularity);
Jung et al. "Communicating visualizations without visuals" (order of description); Frokjaer and
Hornbaek 2005 CUT method; Apple VoiceOver Data Comprehension.

**Decision proposed.** adopt (as design guidance for m5-16: tree, origin, level-on-change,
table kept, synced highlight), with two corrections to the plan: the ARIA-tree-vs-live-region
choice is open, and verbosity control is missing.
