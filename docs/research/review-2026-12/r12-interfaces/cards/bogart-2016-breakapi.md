---
id: bogart-2016-breakapi
title: "How to Break an API: Cost Negotiation and Community Values in Three Software Ecosystems"
authors: Christopher Bogart, Christian Kästner, James Herbsleb, Ferdian Thung
year: 2016
venue: FSE 2016
doi: 10.1145/2950290.2950325
fulltext: https://www.cs.cmu.edu/~ckaestne/pdf/fse16.pdf
local: /home/tux/graphlab/papers/r12-interfaces/2016-bogart-breakapi.pdf sha256:71fca3f6cb419798c3aacc451f9c2f3316a355e8aa0c450f10dbd0dad65c0cad
read: partial
read_parts: [abstract, §1, §4 method (28 interviews), §7 policies and tools, §8 concluding remarks]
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

**Limits.** Interviews; three ecosystems; 2016.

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
