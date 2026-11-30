---
id: rigger-2022-intramorphic
title: "Intramorphic Testing: A New Approach to the Test Oracle Problem"
authors: Manuel Rigger, Zhendong Su
year: 2022
venue: Onward! 2022, 128-136
doi: 10.1145/3563835.3567662
record: crossref:10.1145/3563835.3567662 (arxiv:2210.11228v1)
fulltext: https://arxiv.org/pdf/2210.11228
local: /home/tux/graphlab/papers/r7-trust/2022-rigger-intramorphic.pdf sha256:daf0dc52e38005f2c07b73d95f0fb7e732599aa94d1f77382484fde47a2a4e04
read: partial
read_parts: [abstract, §1-3 (methodology, comparison with regression/differential/metamorphic testing), §4 examples skimmed]
retrieved: 2026-11-30
area: r7-trust
cites: [mckeeman-1998-differential, rigger-2020-norec, rigger-2020-tlp, segura-2016-survey]
cited_by: []
---
**Why here.** Lead (b) from the area lead. A white-box cousin of metamorphic testing that fits
an engine with many interchangeable internal components.

**Problem and contract.** A test oracle that relates the output of the program P on input I
to the output of a *modified* program P' on the same input, for a known relation. Example:
replace `>=` with `<=` in a sort; the output must be the reverse (abstract, §2). A special
case P(I) = P'(I) covers interchangeable components (bubble sort vs quicksort) and builds with
different compilers or options, which is close to differential testing (§3).

**How it works.** The developer, who knows the internals, builds variants of a component with
a predictable effect on the output. Vision paper with three worked examples (AST printing,
etc.; §4). No evaluation.

**Results, with their conditions.** None quantitative; illustrations only.

**Limits.** Authors: variants must be maintained; principled ways to build them are future
work (§3). Mine: no evidence of effectiveness; a variant can share the bug it is meant to find
(the authors' own example notes the reverse sort may share the index bug).

**Takeaways for Everygraph.**
1. *Cheap relations the black-box list misses.* Inside our kernels: WCC with max-label instead
   of min-label propagation must give the same partition (labels mapped); BFS visiting
   neighbours in reverse order must give the same levels; a reducer with reversed block order
   must give the same integer results (and, with ExactSum, the same float bits); PageRank with
   the in-adjacency pull vs out-adjacency push must agree within the fixed-point bound (the
   oracle already uses push in `pagerank_fixed_point`). Where: test-only cfg switches in
   `everygraph-kernels`, run by the plug-in harness beside m3-16. Cost: a switch per kernel.
2. *Order.* After m3-16's black-box relations; intramorphic variants cost code in the product
   crates, so add one only where a seeded bug or mutant survives the black-box set.
3. It names what our cross-configuration identity already is (the P(I) = P'(I) case).

**Safe claims and do-not-claim.** Safe: "intramorphic testing relates outputs of a program and
a modified variant (Rigger & Su 2022)". Do not cite it for effectiveness; it reports none.

**Citation leads.** Zenodo notebook 10.5281/zenodo.7229326 (examples); later applications
of intramorphic testing to DBMSs or compilers (search 2023-2026).

**Decision proposed.** defer (use only to kill survivors of m3-16 and cargo-mutants).
