---
id: been-2010-activeranges
title: Optimizing active ranges for consistent dynamic map labeling
authors: Ken Been, Martin Nöllenburg, Sheung-Hung Poon, Alexander Wolff
year: 2010
venue: Computational Geometry: Theory and Applications 43(3):312–328 (online 2009)
doi: 10.1016/j.comgeo.2009.03.006
record: crossref doi:10.1016/j.comgeo.2009.03.006 (as recorded in missing.md M12)
fulltext: owner download (ScienceDirect), 2026-11-30
local: /home/tux/graphlab/papers/r4-maps/2010-been-activeranges.pdf sha256:04f3bb7574e29cf084e0f433859a16462cf6df6d09a5d79045118c7ac89f3f3a
code: none
read: full
read_parts: [§1 (model, objective, related work), §2 statements and proof outlines (Theorems 1–3), §3 (Theorem 4; §3.2–3.4 statements; §3.5 Algorithm 1, Lemmas 3–5, Theorems 9–12, Corollary 1; §3.6 Algorithm 2, Lemmas 6–7, Theorems 13–14), §4 open problems; appendix skimmed]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: []
---
**Problem and contract.** Labels on a map with continuous zoom and pan, without popping or
jumping and without dependence on the user's navigation history (desiderata of Been et al.
2006). Model: a label is a solid in (x, y, scale); its **active range** is one interval of
scales in which it is shown; active labels must not intersect at any scale. Active range
optimization (ARO) maximizes the total height of active ranges (the integral over scales of
the number of labels shown). *Simple* ARO: a label, once shown, is never removed when
zooming in.

**How it works / Results.**
- Label shapes studied: axis-aligned rectangles with a fixed anchor ("invariant point
  placement"), never sliding or rotating; dilation constant in world coordinates
  (straight extrusions) or **constant on screen (cones with apex at the anchor)**, or a
  mix (frusta). With constant screen size the trace of a label at scale s is its box
  scaled by s about its anchor, so two labels disjoint at one scale stay disjoint when
  zooming in (the cone "contains the vertical line through its apex", § 1).
- Hardness (§ 2): general 1d-ARO with constant dilation is NP-complete even for squares of
  two sizes; **simple 2d-ARO with constant screen size is NP-complete even for congruent
  square cones** (Planar 3SAT reductions).
- Algorithms (§ 3, Table 1): simple 1d-ARO exactly in O(n³); constant-factor
  approximations otherwise. Top-to-bottom fill-down sweep (Algorithm 1, O(n²) generic):
  when a label can be shown without conflict, show it down to the end of its selectable
  range; ties go to the label whose range ends higher; tie order changes the result
  (Fig. 9). 1/4 for congruent square cones (Corollary 1). Level-based small-to-large greedy
  (Algorithm 2): O(log n) levels at scales S_max/2^i; at each level keep active labels and
  add the smallest remaining label that fits; 1/24 for arbitrary square cones (Theorem 13),
  1/4 − ε for congruent ones with denser levels (Theorem 14).
- Open (§ 4): labels of different lengths and fonts, non-rectangular or sliding labels;
  whether any variant has an approximation scheme.

**Limits.** Theory only: no implementation, no data, no user study. Objective = number of
labels integrated over scale, not importance. Guarantees are for squares (or rectangles of
one shape after rescaling), not for text boxes of varied sizes.

**Takeaways for Everygraph** (checked against `docs/spec/egmap.md` § 3.1, § 3.4).
- **Spec § 3.4's consistency argument is sound in this model.** Our labels have fixed
  anchors and constant pixel size: cones in Been et al.'s sense. The spec's sentence "two
  boxes that do not overlap at z do not overlap deeper. A label once on therefore never
  collides again" is the cone property of § 1. The `below` anchor (box hanging under the
  disc's lowest point) is a slanted cone with the anchor on its edge (Fig. 3c): same
  property.
- **Our rule is a variant of Algorithm 2, with a different order and objective.** We
  visit zooms coarse to fine at factor 2 (their levels with α = 2), keep labels already
  on, and add candidates in a fixed order (depth, size, id). Algorithm 2 adds the
  *smallest* trace first; our order favours shallow, large regions. So **no approximation
  guarantee of this paper applies to our rule**, and none could: we maximize importance
  in a fixed order, not label count, and region labels end at `z_off` (not simple ARO).
  Maximizing the count is NP-complete anyway. The spec should cite Been et al. 2010 for
  the model (single active interval, no popping, consistency), not for the quality of the
  selection.
- **The tie order matters** (Fig. 9). Ours is total (id last), so the result is
  deterministic; that is what ARO's history independence needs.
- § 3.1 cites this paper for "an entity drawn at one zoom is drawn at every deeper zoom".
  The paper is about labels; it supports the no-popping desideratum and states it as
  coming from Been et al. 2006 (M11, still unread). Fair as a citation of the desideratum.
- Nothing here changes the frozen spec text. A one-line wording fix is proposed: in § 3.4,
  say that the rule is a greedy in a fixed importance order within the active-range model,
  with no optimality claim.

**Safe claims and do-not-claim.** Safe: "our labels follow the active-range model of Been
et al. (2010): one zoom interval per label, fixed anchors, constant screen size, hence no
popping"; "maximizing the number of labels in this model is NP-complete even for congruent
squares". Do not claim our label choice is optimal or approximately optimal.

**Citation leads.** Been, Daiches, Yap 2006 (M11, the desiderata and the original
heuristic); Gemsa, Nöllenburg, Rutter, consistent labeling of rotating maps (arXiv
1104.5634); Gemsa, Niedermann, Nöllenburg, trajectory-based dynamic labeling (arXiv
1309.3963); Petzold et al. (precomputed label structures, which pop).

**Decision proposed.** adopt as the model behind spec § 3.4; propose the wording fix above
to the spec owner (#69); no algorithm change.
