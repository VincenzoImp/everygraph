---
id: dinur-2003-revealing
title: Revealing information while preserving privacy
authors: Irit Dinur, Kobbi Nissim
year: 2003
venue: PODS 2003
doi: 10.1145/773153.773173
record: openalex:W2110868467
fulltext: https://crypto.stanford.edu/seclab/sem-03-04/psd.pdf (Stanford seminar copy of the paper)
local: /home/tux/graphlab/papers/r10-users/2003-dinur-revealing.pdf sha256:df2751623b6812fc82bbd9acafadb9c442fded3404c2ee379a22d69c2e71e231
read: full
read_parts: [§1–4, Def. 1–3, Thm 2–3, Thm 5 statement and proof idea, appendix on auditors]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [garfinkel-2019-reconstruction, abowd-2018-census, backstrom-2007-wherefore]
---
**Problem and contract.** A database is n private bits; a query is a subset, answered by the
subset sum plus perturbation of magnitude at most E. When does answering many queries let an
adversary rebuild the bits?

**How it works.** Thm 2: with all 2^n queries and E = o(n), an exponential-time adversary
recovers a database within Hamming distance 4E. Thm 3: with E = o(√n), t = n(log n)^2 random
queries and one linear programme (then rounding) recover all but εn bits in polynomial time.
Thm 5: for an adversary limited to time T, perturbation of about √T keeps privacy. Appendix: an
auditor that refuses "dangerous" queries leaks through its refusals; querying {i, i+1} pairs
reveals whether neighbouring bits are equal, leaving two candidate databases.

**Results, with their conditions.** Exact or near-exact answers to many overlapping subset sums
are blatantly non-private; the noise must grow like √n. Refusal-based protection leaks unless
the refusal depends only on what the user already knows.

**Limits.** Binary data, arbitrary or random subset queries, worst-case model. A summary map does
not answer arbitrary subsets: its counts are sums over one nested family of node sets (the region
tree) and sibling pairs. The theorem bites when many overlapping families are released (several
maps, versions, resolutions) or when an interactive system answers arbitrary sets.

**Takeaways for Everygraph.**
- **m9-02 (MCP) and any interactive reveal**: do not implement the summary level as per-query
  refusal ("answer if the count is ≥ k"). Refusals leak (appendix) and auditing is hard. Serve
  agents from the same fixed summary file instead. Cost: none if decided now. Test: an agent
  session can only read what the summary file holds.
- **m5-15**: the reconstruction test should be framed as "many exact counts over overlapping
  sets", not only "subtract a child from a parent". A second summary map of the same graph
  (other k, resolution, seed, or version) creates overlapping sets; that is where this theorem
  applies. See garfinkel-2019-reconstruction for the solver form of the test.
- **m9-12**: noise of order √n on aggregate counts is the price of resisting reconstruction under
  arbitrary queries; DP formalises the trade-off.

**Safe claims and do-not-claim.** Safe: "releasing many exact counts over overlapping groups can
rebuild the underlying data". Do not claim that one summary map is open to this attack; the
theorem assumes overlapping arbitrary queries.

**Citation leads.** Dwork & Nissim 2004 (vertically partitioned data); Kleinberg, Papadimitriou,
Raghavan 2000 (auditing Boolean attributes); Dwork, McSherry, Talwar 2007 (LP decoding).

**Decision proposed.** adopt (threat model for m5-15 test and m9-02 design).
