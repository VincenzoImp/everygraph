---
title: I/O-aware deterministic Leiden beyond the F3 schedule
milestone: Research
labels: type:experiment, area:community, P2, risk:high, size:L, later
---
**Goal.** Find whether deterministic Leiden out of core can read the store about once per sweep, with bytes that fall smoothly with the budget, and keep in-RAM quality. This track may end with "not worth it".

**Context**
- About 70% of level-0 bytes of the product's deterministic Leiden come from per-node refinement draws (r3 T1). It read 305–331 GB at 8 GiB on Friendster, against 263 GB for `MADV_RANDOM` (ADR 0029; REPORT § 4.3).
- r3 § 2 lists six schedules (A–F). B (block-sequential inside a block, frozen state across blocks, overlays committed with integer adds) reads about one store per sweep; D (pLeidenR refinement: one edge per vertex, forest, pointer jumping, prefix sums; `gilbert-2026-pleiden`) is the alternative for refinement if B loses quality; E (a seeded relabelled working copy) is the escape hatch, 1.28× and 1.43× of in RAM at 8 and 4 GiB in the lab (async, FINDINGS § M1-02). B has no source and no run (REPORT § 1 item 7).
- F3 implements the schedule r3 E1 chooses in RAM ({{#f3-02-leiden-schedule}}) and builds out-of-core Leiden on it ({{#m4-04-ooc-leiden}}), with E as the escape hatch. The schedule built draws local moving per block of entries (1.04 stores per sweep on Friendster at 8 GiB) and refinement per node (about 21.8 stores per pass; FINDINGS § F3-02): {{#f3-05-refinement-out-of-core}} measured B and D for refinement (D is E4's pLeidenR) and chose **option B** (ADR 0015 second amendment; FINDINGS § F3-05): 1.01–1.22 stores per refinement pass, Q in today's seed spread; D read 1.77–1.96 stores, fell below the spread on 6 of 8 cells and grew the level-1 quotient up to 2.6×. {{#m4-04-ooc-leiden}} builds B. This track asks what F3 leaves: the bytes out of core (r3 E2), partial residency (E3) and a fully external Leiden; E4 is done (F3-05).
- Static partial residency: give the frames left after the O(n) state to a fixed set of blocks, so bytes per sweep ≈ store × (1 − resident share) (r3 § 2, arithmetic). A CLOCK cache on a cyclic visit keeps almost nothing useful.
- A fully external Leiden would look like DSLM: few sub-rounds, each a sort-based pass (`hamann-2018-dslm` § 3.1).

**Design**
- Production practice: Mt-KaHyPar's deterministic chunking as a shared utility; DetJet's swap prevention (`krause-2025-detjet` § 6).
- The block schedule as a general primitive: "a schedule of blocks, a frozen state, a per-block overlay and a commutative commit", which also serves deterministic CDLP and batched k-core peeling (r3 § 2).
- Experiments in order: E2 (bytes and time on Friendster at 8 GiB, the F3 schedule with the block cache and per-phase `MADV_RANDOM`, cold, interleaved with in RAM); E3 (a pinned resident share at 8, 12, 16 GiB); E4 is done by {{#f3-05-refinement-out-of-core}} (B chosen, D rejected).

**Acceptance criteria**
- [ ] E2 and E3 result files: bytes per sweep against the resident share, and the hash equal to in RAM.
- [x] E4 result file: Q and refined community count against greedy refinement over the seed spread (`bench/results/refinement-ooc/exploratory/`, FINDINGS § F3-05).
- [ ] A go/no-go note per option; a go opens a product issue in the next Leiden milestone.

**Depends on** {{#f3-02-leiden-schedule}}, {{#m4-04-ooc-leiden}}, {{#m8-08-release}}
