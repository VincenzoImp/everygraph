---
id: been-2006-dynamiclabeling
title: Dynamic Map Labeling
authors: Ken Been, Eli Daiches, Chee Yap
year: 2006
venue: IEEE TVCG 12(5):773–780 (VIS 2006)
doi: 10.1109/TVCG.2006.136
record: crossref doi:10.1109/TVCG.2006.136
fulltext: owner download (IEEE Xplore, 2026-11-30)
local: /home/tux/graphlab/papers/r4-maps/2006-been-dynamiclabeling.pdf sha256:3b50660d2f07cb1829657f5de82c79ca3962135d9960230a205bc9a304e259ad
code: none (G-Vis demo, 2002, not checked)
read: full
read_parts: [§1–§6, Lemma 1 and proof, Appendix A (Theorem 2, Lemma 3), Figs. 1–5]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: [been-2010-activeranges]
---
**Problem and contract.** Labels on a map with continuous zoom and pan, chosen at
interactive speed and without "popping". Four desiderata (§1): (D1) labels do not vanish
when zooming in or appear when zooming out (a relaxed form lets a country label vanish when
zooming in); (D2) a visible label moves and scales continuously; (D3) no label appears or
vanishes during panning; (D4) placement and selection depend on the current state only,
not on the history of navigation.

**How it works.**
- Scale is the third dimension. A label's placement over all scales is an extrusion; with
  *invariant point placement* (a fixed anchor point, constant screen size) it is a cone
  (§3, §4, Fig. 5). Selection is one *active range* [s_min, s_max] of scales per label.
- Inverted order (§3): place, then select, both in preprocessing; at interaction time only
  filter (by bucket grid) and show a label iff the scale is in its active range. No
  conflict test runs during interaction.
- **Algorithm G** (§3): labels in a global priority order, highest first; each label gets
  s_max = the smallest scale at which a higher-priority label blocks it, else s_max of the
  map; s_min = 0 (strict D1). **Lemma 1** (§4): under the priority rule ("a blocked label is
  blocked by a higher-priority one") and strict D1, G maximizes Σ s_max.
- Without priorities, choosing optimal active ranges is NP-complete for star-shaped labels
  (Appendix, Theorem 2; conjectured for rectangles).
- **§5, levels of detail.** The relaxed D1 (labels that vanish when zooming in) is handled
  by h levels (h = 8), each labelled separately with G. Popping across level boundaries is
  avoided by labelling from the coarsest level down and giving every label active at the
  boundary a priority high enough to stay active in the next finer level. The authors
  state that this inter-level coordination was **not implemented**.
- Several candidate placements per label: keep the one with the widest active range.
- O(n²) pairs naively; buckets per level cut it; ~12 M labels, ~0.5 M buckets in the
  finest level, 24 labels per bucket on average (§5).

**Results.** A working web demo on TIGER data (USA). No timing table, no user study.

**Limits.** No measurement; no study that the desiderata help users; labels cannot slide.

**Takeaways for Everygraph** (spec `egmap.md` § 3.1, § 3.4; checked against the spec text).
- **The spec's rule is Been's § 5 level scheme, not Algorithm G.** Our builder visits
  zooms coarse to fine, one level per zoom; "a candidate already on stays on" is exactly
  the inter-level coordination of § 5 (carried labels outrank new ones); within a zoom it
  adds candidates in a fixed order, a single-scale greedy. The consistency claims hold:
  D1 (relaxed, through `z_off`), D2–D4 (selection is fixed at build time).
- **Lemma 1 does not apply to our rule.** G processes labels in one global priority order.
  Our rule lets a lower-priority label that is drawn at a coarser zoom keep its place
  against a higher-priority label drawn later: the spec's order is (depth, size, id), but
  `zmin` depends on radius and parent (§ 3.1), so a deep, large region can have a smaller
  `zmin` than a shallow, small one. Under G the shallow label would win. Our region labels
  also end at `z_off`, which Lemma 1 (s_min = 0) does not cover.
- Wording for § 3.4 (#69): "This is the level scheme of Been et al. 2006 § 5 with one level
  per zoom and precedence for labels already shown. It meets their consistency
  desiderata. It does not have the optimality of their global-priority greedy."
- Option, not a decision: Algorithm G with a global priority, restricted to node labels
  (strict D1), would give the priority-optimal result. Each label's `z_on` is the coarsest
  zoom from its `zmin` at which it overlaps no higher-priority label active there; by the
  cone property one check per higher-priority neighbour at max(z, its `z_on`) suffices.
- Cheapest test: add to X8 a count, on lj, of the labels whose `z_on` the two rules set
  differently, and of the shallow labels that a deeper label blocks. If it is near zero,
  keep the spec rule.

**Safe claims and do-not-claim.** Safe: "our labels follow Been et al.'s framework:
placement and selection at build time, one active range per label, invariant anchors,
hence no popping and no dependence on navigation history (2006 § 3)". Do not claim that
our label choice is optimal in their sense (Lemma 1 is for a global priority order and
labels that never vanish when zooming in).

**Citation leads.** Petzold et al. 1999–2003 (reactive conflict graph); Poon and Shin
2005 (adaptive zooming); been-2010-activeranges (read).

**Decision proposed.** adopt the wording fix in § 3.4; experiment (inside X8) on whether
Algorithm G changes the labels enough to matter.
