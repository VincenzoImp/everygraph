---
id: abowd-2018-census
title: The U.S. Census Bureau adopts differential privacy
authors: John M. Abowd
year: 2018
venue: KDD 2018 (invited talk; 1-page abstract, p. 2867)
doi: 10.1145/3219819.3226070
record: crossref:10.1145/3219819.3226070 ; openalex:W2884738118
fulltext: https://hdl.handle.net/1813/60392 (Cornell eCommons: the talk slides)
local: /home/tux/graphlab/papers/r10-users/2018-abowd-census.pdf sha256:65068efcdf0fbd836241ab1ea68facdf6062e62ad073d8c642bf1cd0d46133e1
read: full
read_parts: [all 43 slides; the 1-page ACM abstract (owner download, late papers f)]
local_abstract: /home/tux/graphlab/papers/r10-users/2018-abowd-census-abstract.pdf sha256:801726fd3719f3cafde7bfb30277ab7e605e3468582977352e506d2459348cd7
retrieved: 2026-11-30
area: r10-users
cites: [dinur-2003-revealing]
cited_by: [boninsegna-2025-topdown]
---
**Problem and contract.** Why the 2020 Census moved from swapping and suppression to DP, and the
design of the hierarchical "TopDown" release.

**How it works.** Slides 12–16: the 2010 schema (10,620,683 habitable blocks; 7,703,455,862
published statistics including zeros, about 25 per person). The bureau wrote the linear equations
of more than 5 billion published statistics and reconstructed person-level records "quite
accurately" from PL94 + SF1; "all solutions share some exact images" (block and voting age are
the same in every solution). Slides 22–29: TopDown spends ε1 … ε5 on nation, state, county,
tract, block tables in turn, imposes structural zeros and invariants (bounded DP: the total
population is public), and fits micro-data level by level so that children add to parents.
Slide 21: all algorithms, code and parameters to be released.

**Results, with their conditions.** Internal experiment: reconstruction confirmed; "the risk of
re-identification is small" but reconstruction is declared "an issue, no longer a risk" (slide
15). Slides 35–40: accuracy versus privacy-loss budget curves; the slides show illustrative
optima at (ε 3.5, 94% accuracy) and (ε 1.0, 60%) for two benefit curves — illustrative, not
measured results.

**Limits.** Slides, not a paper; no error tables; the reconstruction details were promised for
later. Census geography is a fixed public hierarchy; Everygraph's regions come from the data.

**Takeaways for Everygraph.**
- **m9-12**: the design to copy is TopDown: noise per level, the root total as an invariant,
  post-processing so that every parent equals the sum of its children, a published budget split.
  Condition: a hierarchy that is public or itself computed privately. Everygraph's Leiden tree is
  neither, which m9-12 must solve first (see nguyen-2016-dpcommunities).
- **m5-15 and the DECISIONS row**: exact hierarchical counts were enough to rebuild a census;
  summary maps are exact hierarchical counts. The safe claim is the narrow one in
  hay-2008-resisting, for a single release.

**Safe claims and do-not-claim.** Safe: "the U.S. Census Bureau found that its exact published
tables allowed reconstruction of person records and moved to DP for 2020". Do not quote the ε
tangency points as results.

**Citation leads.** the later TopDown algorithm paper by Abowd et al. (venue not checked); Kifer &
Machanavajjhala 2011 (no free lunch); Machanavajjhala et al. 2008 (OnTheMap); Dwork & Naor 2010.

**Decision proposed.** adopt (as the model for m9-12), monitor TopDown follow-ups.

**The ACM abstract (read 2026-11-30).** One page: motivation (internal research confirmed
that the 2000 and 2010 disclosure systems were exposed by the Dinur–Nissim reconstruction
theorem), two engineering problems (accuracy for a given privacy-loss budget; letting
policy makers choose the point on the accuracy–privacy curve), and the approach (the Data
Stewardship Executive Policy Committee picks ε after reviewing accuracy–privacy-loss
graphs). It adds nothing to the slides; no takeaway changes.
