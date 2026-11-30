---
id: goldstein-2024-pbt
title: Property-Based Testing in Practice
authors: Harrison Goldstein, Joseph W. Cutler, Daniel Dickstein, Benjamin C. Pierce, Andrew Head
year: 2024
venue: ICSE 2024, 1-13
doi: 10.1145/3597503.3639581
record: crossref:10.1145/3597503.3639581
fulltext: https://harrisongoldste.in/papers/icse24-pbt-in-practice.pdf (author's page; local copy from the earlier review)
local: /home/tux/graphlab/papers/testing/2024-goldstein-pbt-practice.pdf sha256:53a63988b0f41deda475aa2ef47c645a93cccd06cad4a1dbbddf1bd80e2ecd3e
read: partial
read_parts: [abstract, §1, §4.3-4.7 (properties, generators, failure, success, trade-offs), §5 research opportunities RO1-RO7, §6 related work skimmed]
retrieved: 2026-11-30
area: r7-trust
cites: [claessen-2000-quickcheck, maciver-2020-hypothesis, petrovic-2022-mutation]
cited_by: []
---
**Problem and contract.** How do experienced developers use PBT, and where does it fail them?
Qualitative study: 30 semi-structured interviews at one company (Jane Street, OCaml).
Results are counts of participants who mentioned a theme, not measurements.

**How it works.** Interviews, thematic coding (§3). Findings in §4, research opportunities
in §5.

**Results, with their conditions.** Counts are participants out of 30.
- High-leverage scenarios (§4.3): differential/model-based properties 17, round-trip 11,
  classical algebraic properties 11, "catastrophic failure" (no crash) 7. Mantra (P9): PBT is
  most useful with "a really good abstraction with a complicated implementation".
- Generators (§4.4): 17 needed precondition-satisfying inputs; 19 handwritten, 19 derived;
  writing generators is the main friction; distributions are tuned by guesswork (P20).
- Shrinking (§4.5): judged necessary; hand-written shrinkers break invariants.
- Evaluating tests (§4.6): 11 said they do not think enough about whether tests are adequate;
  methods used: example inspection 8, mutation testing 7, code coverage 2, property coverage 1.
- §5: improve differential testing support, generator tuning, shrinking, and tools to
  evaluate testing effectiveness (RO2, RO5-RO7).

**Limits.** One company, one language, a self-selected sample; no data on bugs found. The
authors acknowledge it. It does not compare PBT with other methods.

**Takeaways for Everygraph.**
1. *Our high-leverage cases match.* Differential properties = the oracle's references (NetworkX,
   igraph, scipy); round-trip = format encode/decode and `.eg` write/read; algebraic = m3-16
   relations. Nothing to change; it confirms the plan's focus.
2. *The weak spot is adequacy, also for us.* Our generators have no distribution report and no
   adequacy measure beyond the six seeded bugs. Combine claessen-2000-quickcheck's tally with
   a periodic cargo-mutants run on the kernels *using only the property tests* (mutation
   score of the PBT suite alone), as 7 participants did by hand. Where: the nightly job.
   Cost: CI time only. Caveat from just-2014-mutants: the score says how well tests react to
   small changes, not that kernels are right.
3. *Shrinking that keeps invariants.* Our spec-based strategies shrink toward smaller valid
   families (the oracle's `strategies.rs` header says so) - this is the property participants
   wanted. Keep relations' follow-up graphs derived from the shrunk spec, so a failing relation
   shrinks too.
4. *Model-based tests for the planner and accountant.* Participants used reference models; our
   memory ledger and planner could have a tiny model (budget arithmetic) checked by PBT.
   Experiment when m3-02 stabilises.

**Safe claims and do-not-claim.** Safe: "in 30 interviews at one firm, differential properties
were the most used form and evaluating test adequacy was a common gap". Do not claim
prevalence outside Jane Street or effectiveness of PBT from this paper.

**Citation leads.** Etna (Shi, Keles, Goldstein, Pierce, Lampropoulos; ICFP experience report,
PACMPL 7, 2023, 10.1145/3607860 [50]; journal version arXiv 2603.27002) - a benchmark for
generator strength; Bornholt et al., "Using lightweight formal methods to validate a key-value
storage node in Amazon S3" (SOSP 2021) [9] - PBT plus mutation testing in industry; "An
empirical evaluation of property-based testing in Python" (2025, 10.1145/3764068; lead from
the area lead, not checked).

**Decision proposed.** adopt (adequacy reporting for property tests); monitor Etna.
