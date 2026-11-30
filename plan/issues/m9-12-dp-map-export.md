---
title: Research: a differentially private map export
milestone: Research
labels: type:experiment, area:map, P2, risk:high, size:M
---
**Goal.** Decide whether a map can be shared with a formal privacy guarantee, beyond the k-threshold merging of `reveal="summary"` ({{#m5-15-summary-export}}). This track may end with "not worth it".

**Context**
- Not in 0.1 (decided 2026-11-25, `docs/research/README.md` H9): it breaks promise 3's exact numbers.
- The literature's DP community detection is weak at useful settings: LouvainDP and ModDivisive (Nguyen et al., WPES'16) need ε of 0.1–0.5·ln n (0.5·ln n = 7.0 on youtube, 1.1 M nodes) to be useful, with modularity well below non-private Louvain (read from their figures). Local edge-DP (Mundra et al., PVLDB'25) assumes an untrusted curator, the wrong model for an analyst who holds the graph.
- `reveal="summary"` is a generalized graph in Hay et al.'s sense; differencing across two exports is an open hole (r10 P3).

**Design**
- Production practice: the US Census TopDown algorithm (consistent noisy counts over a hierarchy, post-processed so children sum to the parent; Hay et al., PVLDB'10; Kuo et al., PVLDB'18).
- A labelled `reveal="dp"` design: consistent noisy region counts over a public or DP hierarchy.
- How it meets D14: seeded noise is allowed only if the seed never enters the file; repeated exact releases of one graph allow differencing, so the docs say what a user may publish twice.

**Acceptance criteria**
- [ ] A utility table at ε ∈ {0.5, 1, ln n / 2} on lj and orkut: count error per level and how many top-level regions survive (result files under `lab/`).
- [ ] A note with the design and a go/no-go for a product issue.

**Depends on** {{#m5-15-summary-export}}, {{#m8-08-release}}
