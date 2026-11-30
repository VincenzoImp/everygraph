---
id: heer-2008-generalizedselection
title: "Generalized Selection via Interactive Query Relaxation"
authors: Jeffrey Heer, Maneesh Agrawala, Wesley Willett
year: 2008
venue: CHI 2008
doi: 10.1145/1357054.1357203
record: crossref doi:10.1145/1357054.1357203
fulltext: https://idl.cs.washington.edu/files/2008-GeneralizedSelection-CHI.pdf
local: /home/tux/graphlab/papers/r4-maps/2008-heer-generalizedselection.pdf sha256:43e091add56bb9b1f1de432f0e404ea14f57eef60e9aa197ec58bd384e396e2a
code: none
read: partial
read_parts: [abstract, introduction, the query relaxation model, study set-up (16 subjects, two phases)]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: []
---
**Problem and contract.** Users often mean "items like this one", not the items they
clicked. Model a selection as a declarative query, and let the user *generalize* it by
relaxing the query (widen a range, drop a constraint) with direct manipulation.

**How it works.** A click or lasso yields the items; a relaxation engine proposes queries
that cover them and more (attribute ranges, categories); the user picks or adjusts a
proposal; the selection stays a query, so it also applies to items that change.

**Results.** A controlled study with 16 students (30–45 minutes each) found more accurate
selection queries with the generalization techniques (abstract; tables not read).

**Limits.** Small, student sample; desktop-era interfaces.

**Takeaways for Everygraph.** "Select nodes like this one" is a natural graph operation:
the same community at another level, the same label, a similar degree or score. In the
clause model (synthesis § 3) it is a `point` clause turned into a `predicate` or
`interval` clause by one gesture ("more like this"). Keeping selections as queries, not
id lists, is also what makes them survive a new result or a time window.

**Safe claims and do-not-claim.** Safe: the model and the direction of the study's
finding. Do not quote effect sizes not read.

**Citation leads.** Wills 1996 (missing M10); Vega-Lite `project`; database query
relaxation literature.

**Decision proposed.** adopt as a design idea in the selection proposal ("more like
this").
