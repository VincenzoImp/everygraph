---
id: stylos-2007-constructors
title: "Usability Implications of Requiring Parameters in Objects' Constructors"
authors: Jeffrey Stylos, Steven Clarke
year: 2007
venue: ICSE 2007, 529-539
doi: 10.1109/ICSE.2007.92
fulltext: http://www.cs.cmu.edu/~NatProg/papers/Stylos2007CreateSetCall.pdf
local: /home/tux/graphlab/papers/r12-interfaces/2007-stylos-constructors.pdf sha256:16a5c02f69c44d271d8700f1f8655d79a462eb3fc9abcd9d816bc5a530b5620b
read: partial
read_parts: [abstract, §1, §3 method and participants]
retrieved: 2026-11-30
area: r12-interfaces
record: Crossref (DOI to confirm in references.bib)
cites: []
cited_by: [myers-2016-apiusability]
---
**Problem and contract.** Do required constructor parameters guide programmers, or hinder
them? Thirty professional programmers (personas: opportunistic, pragmatic, systematic)
used .NET APIs in both styles, think-aloud, 2 h 15 min sessions (§3).

**Results, with their conditions.** Contrary to the hypothesis, all three personas
preferred and were more effective with "create-set-call" (an empty object, then
properties) than with required constructor parameters; required parameters caused
"premature commitment" (abstract, §1).

**Limits.** C#/VB, 2007 tools; the paper measures learning, not long-term use.

**Takeaways for Everygraph.**
- `m.export(path, reveal=…)` deliberately has a required parameter with no default
  (api-sketch § 3.8). This is premature commitment on purpose: a privacy forcing function.
  The evidence says it costs learners time; the error message with two ways forward
  (api-sketch § 3.8) is the mitigation and should stay. No change.
- Rust parameter structs with public fields and `Default` (api-sketch § 4) are the Rust
  analogue of create-set-call and fit this evidence; the semver risk is separate
  (`rust-api-guidelines-2026`).

**Safe claims and do-not-claim.** Safe: "professionals preferred optional-then-set to
required constructor parameters in a .NET study (n = 30)". Do not stretch to keyword
arguments in Python, which the study did not test.

**Citation leads.** Clarke's cognitive dimensions work at Microsoft.

**Decision proposed.** monitor.
