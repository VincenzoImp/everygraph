---
id: stylos-2008-placement
title: "The implications of method placement on API learnability"
authors: Jeffrey Stylos, Brad A. Myers
year: 2008
venue: FSE 2008 (16th ACM SIGSOFT International Symposium on Foundations of Software Engineering), 105-112
doi: 10.1145/1453101.1453117
fulltext: https://www.cs.cmu.edu/~NatProg/papers/FSE2008-p105-stylos.pdf
local: /home/tux/graphlab/papers/r12-interfaces/2008-stylos-methodplacement.pdf sha256:1398fcf2c641383be0c555383cf6ee08ee1efb978dcdcc39fea6c7834a13f03b
read: full
read_parts: [§1-7, Fig. 2]
retrieved: 2026-11-30
area: r12-interfaces
record: Crossref doi:10.1145/1453101.1453117
cites: []
cited_by: [myers-2016-apiusability]
---
**Problem and contract.** Does it matter on which class a method sits? Controlled study of
three APIs, each in two versions: the method on a helper class (A), or on the class
programmers start from (B).

**How it works.** Ten Java programmers (1-11 years, median 3), randomly assigned per task,
30 minutes per task, think-aloud, real APIs (email, web authentication) and a nonsense one
("thingies"). Time to combine objects measured with the time to find the starting class
factored out (§4-5).

**Results, with their conditions.** Programmers converged on the same starting classes and
were 2.4-11.2× faster in version B: email 11.2 vs 1 minute; web 15.2 vs 2 minutes;
thingies 6.8 vs 2.8 minutes; Wilcoxon rank-sum p < 0.05 for each task (§5). In A, two of
five did not finish two of the tasks. Causes: not finding an expected method made people
doubt a correct starting class; they had to realize another class was needed, then find
it (§6).

**Limits.** n = 10, all male, Java and Javadoc in 2008; IDE completion and search have
changed; small effect sizes cannot be estimated reliably.

**Takeaways for Everygraph.**
- Supports approved Choice 3 (algorithms as methods on the graph, found with Tab): the
  `Graph` is the starting object. Where: `design/preview/api.md` Choice 3. No change.
- The same rule applies to the other objects users hold. A user holding `c =
  g.communities()` will look on `c` for "analyse community 4"; today that needs
  `g.subgraph(c[4])`, a method on another object. Cheap mitigations already partly
  present: `Table.on_map()`, `Path.on_map()`. Candidates: `c[i].view()` or `c[i].subgraph()`
  returning the view; `pr.top(100).on_map()`. Where: m6-10, m6-09. Test: an agent-driven
  cognitive walkthrough of story 7 starting from `c`.
- Module functions that take the graph (`eg.from_edges`, `eg.read`) are fine: they are
  where a user starts before a graph exists.

**Safe claims and do-not-claim.** Safe: "in a controlled study (n = 10), placing the
method on the starting class made programmers 2.4-11.2× faster at the combining step".
Do not claim a general speed-up factor.

**Citation leads.** Stylos and Clarke ICSE 2007 (required constructor parameters); Ellis
et al. ICSE 2007 (factory pattern); Clarke's Cognitive Dimensions of APIs; Stylos 2009
thesis.

**Decision proposed.** adopt (supports Choice 3); experiment (methods on `Community` and
result tables that lead back to the graph).
