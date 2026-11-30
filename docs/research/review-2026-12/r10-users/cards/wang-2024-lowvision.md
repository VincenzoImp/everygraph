---
id: wang-2024-lowvision
title: How Do Low-Vision Individuals Experience Information Visualization?
authors: Yanan Wang, Yuhang Zhao, Yea-Seul Kim
year: 2024
venue: CHI '24, 15 pages
doi: 10.1145/3613904.3642188
record: crossref:10.1145/3613904.3642188
fulltext: https://pages.cs.wisc.edu/~yeaseulkim/assets/papers/2024_low-vision.pdf (author page; CC BY 4.0)
local: /home/tux/graphlab/papers/r10-users/2024-wang-lowvision.pdf sha256:d9f836093dcb2ed324d92b589f9d9fd8d8b081ee84e9b4152de9f4413309bd58
read: full
read_parts: [Abstract, §1-6, Table 1, Figs. 1-12 (captions)]
retrieved: 2026-11-30
area: r10-users
cites: [szpiro-2016-lowvision, angerbauer-2022-cvd, elavsky-2022-chartability, kim-2021-designspace, sharif-2021-screenreader, lundgard-2022-fourlevel, zong-2022-screenreader]
cited_by: [sechayk-2026-oncursor]
---
**Problem and contract.** Accessible-visualization research targets screen-reader
users; people who use their remaining vision are overlooked. How do low-vision
people read charts with their own assistive technology? Found by this cluster's
search; it is the strongest primary source on the magnification need.

**How it works.** Contextual inquiry over Zoom, about 70 minutes each (M = 72.4)
(§4.1). 11 legally blind low-vision adults (3 women, 8 men, 25-78 years), chosen at
random from 48 survey respondents until themes saturated; acuity 20/150 to 20/800;
fields from full to 2 degrees; 8 with light sensitivity, 5 with colour blindness
(Table 1, §4.5.1). 12 real charts from news and government sites (bar, pie, line,
scatter/bubble); each participant saw 3, explored freely, then did 3 analytic tasks
per chart (Amar et al. taxonomy) (§4.2-4.3). Thematic analysis: 15 themes, 215 codes
(§4.4).

**Results, with their conditions** (qualitative, n = 11).
- All 11 used screen magnifiers or zoom daily; 6 also used screen readers; 3 used
  very large monitors; 3 used colour filters (§4.5.2).
- The default magnification for general use was not right for charts; users wanted
  to change zoom per task with one key (§4.5.5).
- Building an overview was the hardest step: under magnification the chart did not
  fit; users scanned edges or quadrants, counted elements, and still missed corners;
  some wanted the chart smaller (§4.5.4).
- Users memorized legends, positions and patterns to avoid panning back (§4.5.4).
- Colour inversion and dark-mode tools gave inconsistent results; one inverted
  chart came out light grey on light background, another broke the legend
  colours (Figs. 8-9, §4.5.5).
- Screen reader and magnifier "compete" for focus (§4.5.5).
- All participants complained about thin, light, sparse grid lines and ticks.
  The authors compute that a common "helpful" grid line (black at alpha 0.2 on
  white) is 1.6:1 and ggplot2's default 1.3:1, against WCAG 1.4.11's 3:1 (§5.1).
- Low contrast between marks and background, not hue, caused most "colour"
  problems; small size and closeness lowered perceived contrast further (§4.5.6,
  §5.1). Thin leader lines were missed even when they met contrast rules, because
  users did not expect them (§5.1).
- Legend, axes, units and other data points fall outside the zoomed view (§5.1).
- Bar and pie charts were easier than scatterplots; sorted data helped; an axis on
  the right was not found (§4.5.6). Users read labels, not angles or lengths (§5.1).
- Proposed tool goals (§5.3): learn the user's condition; support an overview that
  fits the zoom; show context (axes, units) near the focus; re-render to enforce
  guidelines; place important marks in the usable field.

**Limits.** 11 people, remote, simple chart types; the authors name network diagrams
as untested (§5.4). No performance measures. Visual functions are confounded and
self-reported.

**Takeaways for Everygraph.**
- A user need the plan does not name: magnification. The viewer is a zoomable map
  that people will also magnify with the OS. Under OS magnification the caption
  strip, breadcrumb and legend (top or bottom edges) leave the view. Proposal for
  m5-06: the focused region's name, level, count and "shown X of Y" also appear
  next to the focus (a compact label or the inspection panel docked by the
  selection), and the breadcrumb is reachable by one key. Test: Playwright at
  400% page zoom and a 640 × 360 viewport; assert the focused region's name and
  count are on screen.
- Region outlines (1.5 px at 12%/5% tint on a dark canvas) look like the thin,
  light grid lines users missed here. Product rule in m5-11: outlines and the
  selection ring ≥ 3:1 against the canvas and the fill, and ≥ 2 px at the default
  zoom. Test by pixel sampling.
- Dark canvas only: good for light sensitivity, but OS inversion turns it light and
  may break the palette; Windows forced colours does not reach WebGL. Test with
  Playwright `forcedColors: 'active'` and `colorScheme: 'light'`; record what
  breaks; decide in DECISIONS whether the canvas follows `prefers-contrast` and
  `forced-colors` (for example, a high-contrast palette with thicker outlines).
- The agent-driven session cannot represent this: it sees full screenshots, not a
  2-degree field at 500%. A session can only emulate it by cropping screenshots
  around the pointer; that is a heuristic, not evidence.

**Safe claims and do-not-claim.** Safe: "low-vision users read charts through
magnification and lose context outside the view (Wang et al. 2024, n = 11)." Do not
claim the map supports low-vision users before a session with them.

**Citation leads.** Prakash et al. ASSETS 2024 (low-vision bar-chart perception) and
TVCG 2025 GraphLite (smartphones); Alcaraz-Martinez et al. (WCAG vs non-WCAG charts
with low-vision users); Theofanos and Redish (magnifiers miss context); W3C
low-vision requirements; Zhao et al. (head-mounted enhancement).

**Decision proposed.** adopt: add magnification and forced colours to the m5-11 list
and the m5-06 design; experiment with focus-adjacent context.
