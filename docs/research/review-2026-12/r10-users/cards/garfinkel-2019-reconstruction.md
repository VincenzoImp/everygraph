---
id: garfinkel-2019-reconstruction
title: Understanding database reconstruction attacks on public data
authors: Simson Garfinkel, John M. Abowd, Christian Martindale
year: 2019
venue: Communications of the ACM 62(3):46–53 (reprint of ACM Queue 16(5), 2018)
doi: 10.1145/3287287
record: crossref:10.1145/3287287 ; openalex:W4237413241
fulltext: https://hdl.handle.net/1813/89104 (Cornell eCommons; the ACM Queue version)
local: /home/tux/graphlab/papers/r10-users/2019-garfinkel-reconstruction.pdf sha256:6e19a42220e5cf789c7ecd0e88471934048923e553192ce5450bf69cfa2d7a1a
read: full
read_parts: [whole Queue article, Tables 1–5 described in text, sidebar on SAT/CDCL]
retrieved: 2026-11-30
area: r10-users
cites: [dinur-2003-revealing]
cited_by: []
---
**Problem and contract.** Published tables of exact statistics are constraints on the hidden
records; a solver can find the records consistent with them. Shown on a fictional census block
of 7 people in 2 households.

**How it works.** Table 1 publishes counts, means and medians by sex, race, marital status,
with cells from fewer than 3 people suppressed ("rule of three") and complementary suppression.
Each person has 4 attributes, 28 variables; the 164 constraints become 6,755 Boolean variables
and 252,575 clauses (Sugar → CNF). PicoSAT solves it in about 2 s, Glucose in under 0.1 s (2013
laptop). Suppressed cells still add constraints (a suppressed count is 0, 1 or 2).

**Results, with their conditions.** Table 1 has exactly one solution: the block is rebuilt in
full, despite suppression. Dropping statistic 2A or 2B alone keeps one solution; dropping both
gives 8 solutions that still share 4 exact records. Suppressing statistic 4A as well only raises
the count to 2 solutions (Table 5). "If there are multiple satisfying solutions, then any element
(person) in common among all of the solutions is revealed." The 2010 Census published about 7.7
billion statistics for 308,745,538 people, about 25 per person. Defences: publish much less, or
add noise before or after tabulation; DP formalises the latter.

**Limits.** A toy example; the national-scale claim is argued, not demonstrated here (Abowd
2018 reports the internal experiment). Tabular microdata, not graphs.

**Takeaways for Everygraph.**
- **m5-15's adversarial test should be a constraint solver, not a subtraction script.** Encode
  the summary map as an integer programme over the hidden quantities (sizes of merged members,
  pair weights inside "other", per-node degrees within a region bounded by Hay's min/max), and for
  each hidden quantity compute its feasible interval (min and max); fail the export if an
  interval is a single value or narrower than a stated protection level. This is the
  "feasibility interval" of SDC (hundepool-2026-sdchandbook § 4.2.2). Tools: an LP for bounds is
  enough at our scale per parent block (≤ 64 children); ILP for small oracle graphs. Cost:
  medium; it runs per parent, so it scales. Test: plant a single small child, an "other" with
  one member, and a block of density 1; each must be caught.
- Wording for the docs: suppression and merging do not stop reconstruction in general; they
  stop it here only because each summary map is one nested family of counts (see
  hay-2008-resisting). A second release breaks that premise.

**Safe claims and do-not-claim.** Safe: "exact published counts act as equations; with enough of
them the hidden records follow". Do not claim our merging "leaves nothing to infer" without the
solver test.

**Citation leads.** Kleinberg, Papadimitriou, Raghavan 2000 (auditing is hard); Heule &
Kullmann 2017; the Sugar input at queue.acm.org/appendices/Garfinkel_SugarInput.txt; later census
reconstruction papers (not searched).

**Decision proposed.** adopt — as the design of m5-15's reconstruction test.
