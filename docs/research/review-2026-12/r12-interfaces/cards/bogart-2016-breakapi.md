---
id: bogart-2016-breakapi
title: "How to Break an API: Cost Negotiation and Community Values in Three Software Ecosystems"
authors: Christopher Bogart, Christian Kästner, James Herbsleb, Ferdian Thung
year: 2016
venue: FSE 2016
doi: 10.1145/2950290.2950325
fulltext: https://www.cs.cmu.edu/~ckaestne/pdf/fse16.pdf
local: /home/tux/graphlab/papers/r12-interfaces/2016-bogart-breakapi.pdf sha256:71fca3f6cb419798c3aacc451f9c2f3316a355e8aa0c450f10dbd0dad65c0cad
read: full
read_parts: [all sections: abstract, §1, §2 state of the art, §3 methods and validity check, §4 case overview, §5 planning changes, §6 coping with upstream change, §7 choices and politics, §8; §2, §4-6 completed 2026-11-30 in the continuation round]
retrieved: 2026-11-30
area: r12-interfaces
record: Crossref doi:10.1145/2950290.2950325 (seed resolution)
cites: []
cited_by: [ochoa-2022-breaking]
---
**Problem and contract.** Who pays for a breaking change, and how do ecosystems decide?
Multiple case study of Eclipse, R/CRAN and Node.js/npm; 28 developer interviews plus
policy documents.

**Results, with their conditions.** The ecosystems differ by values: Eclipse values
stability (API Tools checks every change against the version number), CRAN values
timely access to current research (packages must work with the newest versions of their
dependencies; maintainers fix downstream), npm values ease for developers (semver,
breaking changes cheap). Tools enforce policies or lower their cost; most developers
did not know alternatives. Recommendation: make community values and their trade-offs
explicit.

Details from the full read. §2: the paper counts changes of behaviour and performance
as breaking, not only signatures; Decan et al. found about 1 in 20 CRAN updates
incompatible, causing 41% of errors in dependent releases. §5.1: the most frequent
trigger of breaking changes was technical debt (names, object models), then efficiency
and bug fixes; users who depend on buggy behaviour turn fixes into breaks. One R
maintainer (R4) worried that improved methods change results and harm reproducible
research. §5.2: mitigations are deprecation, parallel releases, and a **façade split**:
a simple stable API for most users beside a detailed changing API for experts (E5).
§6: most developers monitor upstream reactively, through CI and notifications; CRAN runs
every downstream package's tests before accepting an upstream release. §7: in Eclipse,
breaking changes were sometimes shipped without a major version bump to spare
downstream churn: policy and practice diverge.

**Limits.** Interviews (28, validated by 6 respondents); three ecosystems; 2016.

**Takeaways for Everygraph.**
- Everygraph ships into three ecosystems at once (PyPI, crates.io, npm for the viewer)
  with different habits. api-sketch § 2.10 already states what is stable in 0.1 and what
  is not; the paper says to state the value behind it too (stability of names and file
  formats over speed of change, or the reverse), once, in the docs and the release
  policy of m8-08.
- An automated compatibility check is what makes a stability value affordable (Eclipse
  API Tools). The equivalents: `cargo semver-checks` for crates, a golden test of the
  Python public names and signatures (a stub diff), and the JSON schemas' compatibility
  rules (ux-contract § 3.6). Where: m8-08. Cost: CI jobs. Test: a deliberate rename
  fails CI.

- Full-read additions. (1) The façade split is api-sketch's stable/‡ split; the paper
  supports marking it in code, not only in docs (T11's runtime marker). (2) Behaviour
  and performance changes are breaking for users: Everygraph's "results not identical
  across versions" (§ 2.10) needs to be said in release notes per change, with the
  `reveal=` fields that changed, because scientific users read changed numbers as
  breaks (R4). (3) CRAN's reverse-dependency check is the model for testing an
  `nx-everygraph` backend against downstream suites (T2), and the paper shows
  ecosystems that run it accept the cost.

**Safe claims and do-not-claim.** Safe: "ecosystems allocate the cost of breaking changes
differently, according to stated values (28 interviews)". Do not rank ecosystems.

**Follow-up read.** Bogart et al., "When and how to make breaking changes: policies and
practices in 18 open source software ecosystems" (TOSEM 2021; local
/home/tux/graphlab/papers/r12-interfaces/2021-bogart-breakingchanges.pdf; read: abstract
and §1): all 18 ecosystems share stability and compatibility as values but differ in
others, and support them in diverse ways.

**Citation leads.**
Raemaekers et al. on Maven; Decan and Mens on semver adoption.

**Decision proposed.** adopt (state the stability value; automate the API diff in CI).
