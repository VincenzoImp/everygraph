---
id: forsell-2010-heuristics
title: "An heuristic set for evaluation in information visualization"
authors: Camilla Forsell, Jimmy Johansson
year: 2010
venue: AVI 2010 (Proceedings of the International Conference on Advanced Visual Interfaces), pp. 199–206
doi: 10.1145/1842993.1843029
record: crossref:10.1145/1842993.1843029
fulltext: none read. No open copy found (Unpaywall: none; Semantic Scholar: none; ACM DL closed; ResearchGate needs a login).
local: none
read: secondary
read_parts: [description in wall-2019-value §2 (OSTI copy, text lines 158–166)]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [wall-2019-value]
---
**Problem and contract.** Which heuristics explain the usability problems found in
information-visualization evaluations? Not read in the original.

**How it works / Results.** As described by Wall et al. 2019 (§2): the authors compiled 63
published heuristics, tested them against 74 usability problems from earlier InfoVis
evaluations, and kept the ten that covered 87% of the 74 problems. Wall et al. add that
the broad wording may be read differently by different evaluators (citing Tarrell et al.)
and that the set was tested on usability problems only, not on support for analysis and
reasoning. The heuristic names and the rating procedure were not seen in a primary text.

**Limits.** Secondary only. Problems came from earlier studies, chosen by the authors;
"coverage" is how well a heuristic explains a known problem, not how many new problems
it helps find.

**Takeaways for Everygraph.** Nielsen's ten heuristics are for general interfaces. A map
viewer of nested regions has visualization-specific failure modes (encoding, data
reduction, spatial organization) that a vis-specific set is meant to cover. Adding one
vis-specific set to m5-06's heuristic pass costs little; with the evaluator effect
(`hertzum-2001-evaluatoreffect`) neither set makes the pass complete. Where: m5-06 and the
DECISIONS row "Usability, accessibility and hardware checks". Read the original before
listing its ten heuristics in the issue.

**Safe claims and do-not-claim.** Safe (via Wall 2019): "a set of ten InfoVis heuristics
chosen from 63 covered 87% of 74 known problems". Do not list its heuristics from memory.

**Citation leads.** Forsell 2012 (IV, heuristic evaluation in InfoVis); Zuk & Carpendale
2006 (cognitive and perceptual heuristics); Tarrell et al. 2014 (BELIV, heuristic
evaluation pitfalls); Hearst et al. 2016 BELIV "Information visualization heuristics in
practical expert evaluation" (10.1145/2993901.2993918).

**Decision proposed.** experiment (add a vis-specific heuristic set beside Nielsen's in the
m5-06 pass; full text in missing-evalmethods.md).
