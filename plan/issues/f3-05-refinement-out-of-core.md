---
title: Refinement out of core: options D and B measured, one chosen before out-of-core Leiden
milestone: F3 · Communities and hierarchy
labels: type:experiment, area:community, P0, risk:high, size:M
---
**Goal.** A measured choice of how Leiden's refinement reads a graph that does not fit, made before {{#m4-04-ooc-leiden}} builds on it.

**Context.** {{#f3-02-leiden-schedule}} (PR #526) moved local moving to block-granular sub-rounds: on Friendster level 0 at 8 GiB local moving reads 1.04 stores per sweep (model 1.07, 2.09 before) and the total fell from 330.7 to 288 GB. Refinement still draws per node and reads about 21.8 stores per pass, the largest share of the bytes. Option A (blocks in refinement too) breaks refinement on graphs with locality (r3 E1: roadNet-CA Q 0.40 against 0.99). Option B (block-sequential, cross-block-synchronous sub-rounds) was never built; option D is r3 E4 (`docs/research/review-2026-12/r3-communities/synthesis.md` § 5). Option E (a seeded relabelled working copy) is the fallback (lab 1.28–1.43× under 8 and 4 GiB, FINDINGS § M1-02).

**Design.** Build B and D as lab arms on the production schedule; measure stores per refinement pass, quality within the seed spread and hashes at 1/4/16 threads, on social, web and road graphs and Friendster at 8 GiB. Production practice: block-wise processing as in out-of-core label propagation and partitioners (Mt-KaHyPar's deterministic mode).

**Acceptance criteria**
- [x] B and D measured against today's rule on lj, orkut, roadNet-CA, web-google, twitter-sym or sk-2005, and Friendster level 0 at 8 GiB: stores per refinement pass, Q within the seed spread, one hash per graph at 1/4/16 threads.
- [x] A recorded decision (ADR 0015 amendment): B, D, or option E for refinement out of core, with the numbers.
- [x] {{#m4-04-ooc-leiden}} names the chosen option.

**Depends on** {{#f3-02-leiden-schedule}}
