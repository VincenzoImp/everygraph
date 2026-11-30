---
id: zhao-2026-replication
title: Do Coverage and Mutation Scores of LLM-Generated Test Suites Correlate with Their Effectiveness? (Replicability Study)
authors: Junda Zhao, Shurui Zhou, Eldan Cohen
year: 2026
venue: ISSTA 2026 (PACMSE 3(ISSTA), art. ISSTA002)
doi: 10.1145/3832093
record: crossref:10.1145/3832093 (arxiv:2607.22880v1)
fulltext: https://arxiv.org/pdf/2607.22880
local: /home/tux/graphlab/papers/r7-trust/2026-zhao-mutation-replication.pdf sha256:9ee979180b0f82d76328c34066360eaa69ad1877bfb08cef7a699285988857e7
read: partial
read_parts: [abstract, §1, §3.1-3.3 (RQs, subjects, models), RQ1-RQ3 summaries, §7 discussion head, §8 threats, §9]
retrieved: 2026-11-30
area: r7-trust
cites: [just-2014-mutants]
cited_by: []
---
**Why this one (item 15).** It is a 2026 replication of the two *negative* results on proxy
metrics - Inozemtseva & Holmes (coverage) and Papadakis et al. (mutation score vs real faults,
both showing correlations shrink once suite size is controlled) - in the setting that now
matters to us: tests written by LLMs. Everygraph's tests are largely written by LLM agents.

**Problem and contract.** For LLM-generated unit test suites, do coverage and mutation score
correlate with real-bug detection? Two settings: tests generated from the *fixed* code
(regression setting) and from the *buggy* code (bug-finding setting). Defects4J v3.0 Java
bugs, 11 LLMs (base and reasoning), temperature 0, > 100,000 generated tests (§3, §8).

**How it works.** Replays the two older protocols: correlations (Pearson, Kendall τ) between
suite size, coverage (statement, branch, MC/DC), mutation score (raw, normalised) and
real-bug detection, with and without size control, in three views: combined, intra-model,
inter-model (one point per model) (§3).

**Results, with their conditions.**
- Size is only weakly correlated with mutation score; it is not the dominant confounder here,
  unlike the original studies (RQ1 summary).
- Tests from fixed code: across models, coverage correlates moderately, some criteria
  strongly, with bug detection (RQ2).
- Tests from buggy code: coverage-detection correlations are "uniformly weak" in all views;
  mutation analysis "is not applicable" (RQ2, §1).
- Mutation score vs bug detection: at most moderate combined (Pearson 0.475-0.511 with
  average aggregation, Kendall below moderate), weak within a model, moderate to strong only
  across models (RQ3).

**Limits.** Authors: Java/Defects4J only, one prompt workflow, inter-model view has 11 points,
possible training-data contamination (§8). Mine: unit tests of single methods, far from
oracle-style property tests; I read the summaries, not every table.

**Takeaways for Everygraph.**
1. *Answer to "what a mutation score does not tell" (decision 3).* When tests are written
   from code that may already be wrong, the tests encode its behaviour; mutants are changes
   of that code, so killing them shows *sensitivity to change*, not that the current answer is
   right. Our LLM-written tests are in exactly this position. Hence: mutation score is a
   regression-strength signal; correctness evidence must come from oracles independent of
   the implementation (references, m3-16 relations derived from the semantics spec).
2. *Rule for agents writing tests.* A test's expected values must come from the spec, a
   reference, or a relation - never from running the code under test. Where: CONTRIBUTING.md
   testing section. Cost: one paragraph. Falsifiable: sample 20 recent kernel tests; count
   expected values computed by the code itself.
3. Comparing tools or models by mutation score is meaningful only across many suites
   (inter-model view); per-PR scores carry little information - consistent with
   petrovic-2022-mutation's choice not to show scores.

**Safe claims and do-not-claim.** Safe: "for LLM-generated tests written from buggy code,
coverage did not track real-bug detection, and mutation analysis does not apply (Zhao et al.
2026)". Do not generalise to property-based or differential tests; not studied.

**Citation leads.** Papadakis et al., "Are mutation scores correlated with real fault
detection?" (ICSE 2018); Inozemtseva & Holmes (ICSE 2014); Yang et al.'s LLM test-evaluation
pipeline (cited in §3.4); Chen et al. 2020 ASE "Revisiting the relationship between fault
detection, test adequacy criteria, and test set size" (cited in petrovic-2022-mutation's refs).

**Decision proposed.** adopt (the interpretation rule and the "expected values from outside
the code" rule for agent-written tests).
