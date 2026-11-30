---
id: sechayk-2026-oncursor
title: Improving Low-Vision Chart Accessibility via On-Cursor Visual Context
authors: Yotam Sechayk, Hennes Rave, Max Rädler, Mark Colley, Zhongyi Zhou, Ariel Shamir, Takeo Igarashi
year: 2026
venue: CHI '26, 21 pages
doi: 10.1145/3772318.3791165
record: crossref:10.1145/3772318.3791165 ; arxiv:2603.02498
fulltext: https://arxiv.org/pdf/2603.02498 (CC BY 4.0)
local: /home/tux/graphlab/papers/r10-users/2026-oncursor-lowvision.pdf sha256:e7f8cec67d8f523b0412c5adf936ae18b441303562f2a77e5ada004697772478
read: partial
read_parts: [Abstract, §1, §2, §3.4 (formative findings), §5.1, §5.4-5.5 (results text), §6.1-6.3; §4 design and appendices skimmed; Table 4 not read]
retrieved: 2026-11-30
area: r10-users
cites: [elavsky-2022-chartability, kim-2021-designspace, wu-2021-idd, wang-2024-lowvision, szpiro-2016-lowvision, zong-2022-screenreader]
cited_by: []
---
**Problem and contract.** Magnification gives detail and loses context. Can context
(axes, legend, grid lines, overview) be brought to the pointer for low-vision
individuals (LVI) without replacing their assistive tools? Found by this cluster's
search; the only controlled comparison found of focus+context and
overview+detail for low-vision chart reading.

**How it works.** Formative study with 5 LVI on 12 chart types (Mini-VLAT) (§3).
Two pointer-based methods (§4): Dynamic Context, a compact layout of axes values,
legend and a crosshair around the pointer (focus+context); Mini-map, a small
overview with the current view marked (overview+detail). Both work alongside the
user's own magnifier and colour filters. Comparative study (§5): 22 LVI (23-66
years; 4 not legally blind), within subjects, counterbalanced, baseline vs
Mini-map vs Dynamic Context, about 90 minutes, $30. During the study 14 used a
screen magnifier, 10 browser zoom, 3 pinch zoom, 5 full-screen colour filters, 3
high-contrast themes (§5.1). Measures: Mini-VLAT score and time, pointer traces,
NASA-TLX-style items, SUS, sense-of-access items; LME and ART ANOVA with Tukey.

**Results, with their conditions.**
- Formative: LVI read title, axes or legend, then data; inconsistent legend
  positions wasted effort; spread-out context forced repeated panning; users
  wanted context near the data (§3.4.3).
- Accuracy and time did not differ between conditions: scores 7.39 baseline, 6.52
  Mini-map, 6.23 Dynamic Context (of 12); times 253 s, 292 s, 288 s (§5.5.1).
- SUS: Dynamic Context 76.36, Mini-map 61.82, baseline 52.39; F(2, 32) = 9.264,
  p < .001, ηp² = 0.367; Dynamic Context > baseline (§5.5.4). Effort and physical
  demand were lower with Dynamic Context (p = 0.027, p = 0.030 post hoc).
- Mini-map was "too small and inaccessible" for many; an overview for LVI must be
  abstracted, not a shrunken copy (§6.1.2).
- Integration broke with colour tools: high-contrast themes overrode the
  prototype's colours; inversion turned the dimming white; magnifiers that keep the
  pointer inside the magnified area clipped the context near edges (§5.5.2).
- Dynamic Context raised visual load, worst for double vision and 400%+
  magnification (§6.1.2).

**Limits.** Learning effect across similar chart variants (§6.3); 22 people with very
different workflows; subjective gains without performance gains; F(2, 32)
degrees of freedom suggest fewer than 22 in the model (not explained in the text
read). Charts, not maps; manual chart extraction.

**Takeaways for Everygraph.**
- Supports wang-2024-lowvision's proposal for m5-06: put the focused region's
  name, level and count next to the focus, not only in the caption strip. Measure
  with people before claiming benefit: here, preference rose and accuracy did not.
- Do not count on a minimap for low-vision users; if the viewer gets an overview
  inset, make it abstract (few regions, no text) and large enough to adjust.
- Any overlay drawn on the map must survive inversion and forced colours: add these
  modes to the Playwright screenshot set (m5-11).

**Safe claims and do-not-claim.** Safe: "context near the pointer raised usability
ratings for 22 low-vision users, without changing accuracy (Sechayk et al. 2026)."
Do not claim it improves comprehension.

**Citation leads.** Prakash et al. 2024/2025 (low-vision bar charts; GraphLite);
Alcaraz-Martinez et al.; Billah et al. (magnifier web navigation); VeasyGuide
(arXiv 2507.21837); Wobbrock et al. ability-based design.

**Decision proposed.** experiment (after 0.1, with low-vision participants); for 0.1
only the cheap parts: context next to the focus, overlays tested under forced
colours and inversion.
