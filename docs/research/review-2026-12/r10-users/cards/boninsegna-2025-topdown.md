---
id: boninsegna-2025-topdown
title: Differentially private release of hierarchical origin/destination data with a TopDown approach
authors: Fabrizio Boninsegna, Francesco Silvestri
year: 2025
venue: Proceedings on Privacy Enhancing Technologies 2025(3):29–43
doi: 10.56553/popets-2025-0087
record: crossref:10.56553/popets-2025-0087
fulltext: https://petsymposium.org/popets/2025/popets-2025-0087.pdf (open access, CC BY 4.0)
local: /home/tux/graphlab/papers/r10-users/2025-boninsegna-topdown.pdf sha256:5814b16fdf4474d2353dbc936f51c13ae2d32905778f2f604905681478f0e471
code: https://github.com/aidaLabDEI/TDA_hierarchical (not read)
read: partial
read_parts: [§1–3 (problem, related work, DP background), §4 tree construction and privacy proof sketch, §5 experiments (setup, Fig. 3–4 text, footnote 10), §6 conclusion; Theorem 11 proof skimmed]
retrieved: 2026-11-30
area: r10-users
cites: [abowd-2018-census, hay-2010-consistency]
cited_by: []
---
**Problem and contract.** Release flows between areas (origin → destination counts) at every
level of a fixed geographic hierarchy, under DP, so that coarse flows are more accurate than fine
ones ("zoom-in"), children add to parents, and few false flows appear. Unit of privacy: one trip;
bounded DP (total count invariant). The hierarchy is public.

**How it works.** The O/D table is parsed into origin and destination trees (each pair of areas
at a level is a node whose children refine origin then destination). InfTDA = TopDown: at each
level add discrete Gaussian noise (zCDP), then post-process the noisy children so they are
non-negative integers summing to the already fixed parent, minimising the Chebyshev (ℓ∞)
distance with an integer optimiser (IntOpt) that removes small values first. Thm 1: maximum
absolute error at level ℓ is Õ(√(ℓ³g)) for g levels.

**Results, with their conditions.** ISTAT 2011 commuting data, 28,805,440 commutes; experiments
cut at municipality level (~500,000 non-zero O/D pairs out of more than 65 million possible),
tree depth 6; ε ∈ {0.1, 1, 10}, δ = 10⁻⁸, uniform budget across levels, 10 runs (Fig. 3). TopDown
methods give maximum absolute error "of about 100 (resp. 1000)" at ε = 1 (resp. 0.1) (text on
Fig. 3), error grows towards finer levels, InfTDA has fewer false positives than TDA variants and
is the fastest TopDown method; a stability-based histogram is about an order of magnitude more
accurate on municipality flows but poor on range queries. Footnote 10: with ε = 10 an attacker's
prior suspicion of 10% can rise to 99.9%; with ε = 1, to 23%.

**Limits.** Public hierarchy; one trip per person (sensitivity grows with trips per person, §4);
error bars are min–max over 10 runs; real data only Italian commuting. Our case differs: the
"areas" (regions) are computed from the same private graph.

**Takeaways for Everygraph.**
- **m9-12 has a direct template**: region sizes and pair weights between regions at every level
  of the map tree are an O/D table over a hierarchy (edge = trip). InfTDA gives consistent,
  non-negative integer counts with an error bound per level, i.e. a `reveal="dp"` map that still
  "adds up". Condition: the region tree must be public or produced privately (nguyen-2016-
  dpcommunities), and edge-level DP protects one relationship, not a person.
- Its footnote gives the plain-language reading of ε that m9-12 should put next to any ε table;
  ε = ln n / 2 (about 7 on lj-sized graphs) is in the weak range.
- Licence of the code unknown (not read); the algorithm is described well enough to reimplement.

**Safe claims and do-not-claim.** Safe: "hierarchical pairwise counts can be released under DP
with children summing to parents and error bounded per level, given a public hierarchy". Do not
claim it applies to a data-derived hierarchy.

**Citation leads.** the Census TopDown paper, their ref. [1]; Cormode et al. (sparse DP histograms);
Aumüller et al.; Desfontaines et al. (sparse histograms); OpenDP library.

**Decision proposed.** experiment — the reference design for m9-12's note.
