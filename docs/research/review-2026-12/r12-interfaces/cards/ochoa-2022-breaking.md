---
id: ochoa-2022-breaking
title: "Breaking Bad? Semantic Versioning and Impact of Breaking Changes in Maven Central"
authors: Lina Ochoa, Thomas Degueule, Jean-Rémy Falleri, Jurgen Vinju
year: 2022
venue: Empirical Software Engineering 27, 61
doi: 10.1007/s10664-021-10052-y
arxiv: 2110.07889
fulltext: https://arxiv.org/pdf/2110.07889
local: /home/tux/graphlab/papers/r12-interfaces/2022-ochoa-breaking.pdf sha256:d71054d4049eaa3504923c6d095179a278bd8e5f90ca47514d663d06e59e25d6
read: partial
read_parts: [abstract, §1, summary of results (§6), RQ results on semver compliance]
retrieved: 2026-11-30
area: r12-interfaces
record: arXiv:2110.07889 (journal DOI to confirm in references.bib)
cites: [bogart-2016-breakapi]
cited_by: []
---
**Problem and contract.** Do Java libraries on Maven Central follow semantic versioning,
and how many clients do breaking changes hit? A differentiated replication of Raemaekers
et al. with a new bytecode tool (Maracas).

**Results, with their conditions.** 119,879 library upgrades and 293,817 clients: 83.4%
of upgrades comply with semver, and compliance rose over time; still 20.1% of non-major
upgrades break; most breaking changes touch code no client uses; 7.9% of clients are
affected (abstract, §6).

**Limits.** Java only; static compile-level breakage, not behavioural changes.

**Takeaways for Everygraph.**
- One in five non-major releases breaking, even in a disciplined ecosystem, is the base
  rate a project without automated checks should expect. Supports the CI API-diff of
  `bogart-2016-breakapi`.
- "Most breaking changes affect code no client uses" argues for a small public surface:
  every public name is a liability only if used, but Everygraph cannot see use (no
  telemetry, D7). A small surface (Choice 13, § 8 non-goals) is the cheap substitute.
- Behavioural changes (different results) are outside such tools; Everygraph's
  algorithm version in the cache key and "not identical across versions" (§ 2.10) is the
  honest counterpart.

**Safe claims and do-not-claim.** Safe: "83.4% of Maven Central upgrades complied with
semver; 20.1% of non-major upgrades still broke (2022)". Do not transfer the rates to
PyPI or crates.io.

**Citation leads.** Raemaekers et al. 2017; Decan and Mens 2019 (semver in four
ecosystems); cargo-semver-checks studies of crates.io.

**Decision proposed.** adopt (supporting evidence).
