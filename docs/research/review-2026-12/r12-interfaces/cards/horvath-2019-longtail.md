---
id: horvath-2019-longtail
title: "The Long Tail: Understanding the Discoverability of API Functionality"
authors: Amber Horvath, Sachin Grover, Sihan Dong, Emily Zhou, Finn Voichick, Mary Beth Kery, Shwetha Shinju, Daye Nam, Mariann Nagy, Brad Myers
year: 2019
venue: VL/HCC 2019, 157-161
doi: 10.1109/VLHCC.2019.8818681
fulltext: http://www.cs.cmu.edu/~NatProg/papers/Horvath-VL-HCC-2019.pdf
local: /home/tux/graphlab/papers/r12-interfaces/2019-horvath-longtail.pdf sha256:375dc3c8496f3c78ccb34748b7876577dd92f79b13007cf2f8b59f08f400dd6a
read: full
read_parts: [all sections, Fig. 1]
retrieved: 2026-11-30
area: r12-interfaces
record: Crossref (DOI to confirm in references.bib)
cites: []
cited_by: []
---
**Problem and contract.** How do programmers discover the functions of an unfamiliar API?
Mining of Apache Beam and PySpark client code, then a lab study of Beam (Python, PyCharm).

**Results, with their conditions.** Use is Zipf-like: a few transforms dominate, a long
tail is rarely used (Fig. 1). Lab: ten participants, none fully succeeded; the three with
Spark/Hadoop experience found more correct transforms (mode 5 vs 2; t-test p < 0.02,
d = 2.44). Prior experience was the strongest factor; a top-down "read the docs first"
style found less. Searches failed when users typed the vocabulary of other APIs ("pair",
"tuple"); the authors suggest documentation keywords from other APIs' vocabulary.

**Limits.** n = 10, one API, short tasks; effect sizes from tiny groups.

**Takeaways for Everygraph.**
- Users arrive with NetworkX, igraph and pandas vocabulary. Choice 13 chose short names
  (`components`, `kcore`) over NetworkX's (`connected_components`, `core_number`). The
  evidence does not argue for changing the names; it argues for a mapping in the docs and
  in docstrings: a "coming from NetworkX / igraph / NetworKit" table, and the other
  libraries' names as search keywords. Where: m8-02 docs site, m6-01 docstrings. Cost:
  one table. Test: an agent primed with NetworkX finds `kcore` from "core_number" in the
  docs search.
- The long tail: a small set of functions carries most use, which supports a small 0.1
  surface and the "when to use something else" page (`choices.md` E2).

**Safe claims and do-not-claim.** Safe: "prior experience with a similar API was the
strongest factor in discovering functions (small lab study, n = 10)". Do not cite the
effect size as robust.

**Citation leads.** Thummalapenta and Xie (API usage mining); Nam et al. MARBLE (ASE 2019).

**Decision proposed.** adopt (a cross-library name map in the docs).
