---
id: hay-2010-consistency
title: Boosting the accuracy of differentially private histograms through consistency
authors: Michael Hay, Vibhor Rastogi, Gerome Miklau, Dan Suciu
year: 2010
venue: PVLDB 3(1–2):1021–1032
doi: 10.14778/1920841.1920970
record: crossref:10.14778/1920841.1920970
fulltext: https://arxiv.org/abs/0904.0942
local: /home/tux/graphlab/papers/human-factors/2010-hay-dp-histograms-consistency.pdf sha256:2bcf96c7336408f56a803bad8cd3ea3b648154367f3c0ad55c22ed7ef6a1f604
read: partial
read_parts: [§1, §3 (unattributed histograms, Thm 2), §4 (hierarchical query H, Prop. 4, Thm 3–4), §5 opening; the extracted text has overlapping layers, so some formulas were unreadable]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [kuo-2018-countofcounts, boninsegna-2025-topdown]
---
**Problem and contract.** DP answers to many related counts are noisy and inconsistent (a total
differs from the sum of its parts). Post-process the noisy answers to the most likely consistent
ones; post-processing costs no privacy.

**How it works.** Universal histogram: ask for every interval of a k-ary tree over the domain
(query H). Prop. 4: sensitivity of H is the tree height ℓ, so each count gets Laplace(ℓ/ε)
noise. A two-pass closed-form least-squares estimate (up from leaves, then down from the root)
makes every parent equal to the sum of its children (Thm 3). For unattributed histograms (sorted
counts such as a degree sequence) isotonic regression restores order (Thm 2).

**Results, with their conditions.** Thm 4: the consistent estimate is the best linear unbiased
one and its range-query error is O(ℓ³/ε²); Thm 2: degree-sequence error drops from Θ(n/ε²) to
O(d log³n/ε²) with d distinct values. Experiments on NetTrace, a social network and search logs
(figures; not re-read numerically here).

**Limits.** The tree is over a public domain; edge- or record-level DP; graph use is limited to
degree sequences.

**Takeaways for Everygraph.** For m9-12: consistency post-processing gives a DP map where every
parent equals its children's sum, the property the viewer and the caption rely on. The height
of the tree multiplies the noise: Everygraph's capped tree (≤ 64 children, a few levels deep on
lj) keeps ℓ small, which helps. Node counts per region have sensitivity ℓ under adding one node;
`internal`, `volume` and pair weights change by the node's degree, so node-level DP needs degree
bounding first.

**Safe claims and do-not-claim.** Safe: "consistent DP hierarchical counts are possible and more
accurate than naive noise". Do not claim it solves a data-dependent hierarchy.

**Citation leads.** Qardaji et al. (near-optimal fan-out, cited in kuo-2018-countofcounts); Kuo et al. 2018.

**Decision proposed.** monitor (input to m9-12).
