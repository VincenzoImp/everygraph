---
id: nilizadeh-2014-community
title: Community-enhanced de-anonymization of online social networks
authors: Shirin Nilizadeh, Apu Kapadia, Yong-Yeol Ahn
year: 2014
venue: ACM CCS 2014, pp. 537–548
doi: 10.1145/2660267.2660324
record: crossref:10.1145/2660267.2660324
fulltext: https://homes.luddy.indiana.edu/kapadia/papers/community-based-deanon.pdf (author page)
local: /home/tux/graphlab/papers/r10-users/2014-nilizadeh-community.pdf sha256:d3835d8e532ce96ce34360e1c3949a615f92e3b5a6fc88554eed0d64327f2f33
read: partial
read_parts: [abstract, §1–4 (4.1 community mapping), §5 anonymity measure, §6 datasets and setup, §7 results text for Fig. 3–4, scalability paragraph; related work skimmed]
retrieved: 2026-11-30
area: r10-users
cites: [narayanan-2009-deanonymizing, hay-2008-resisting]
cited_by: [ji-2017-survey]
---
**Problem and contract.** Strengthen structural de-anonymization (anonymized graph vs. an
identified reference graph with large overlap) by first matching communities, then nodes.

**How it works.** Run Infomap on both graphs; build for each a **weighted graph of communities,
"where each community is a node and a weighted edge between two communities represents the
number of connections between nodes in two communities"** (§4.1.2); map communities with seeds
and a weighted propagation on this coarse graph; then map nodes inside matched communities, then
globally (Narayanan–Shmatikov propagation). Anonymity measured as entropy over candidate
mappings (bits). Data: arXiv cond-mat co-authorship (36,458 nodes, 171,735 edges), a Twitter
mention graph (90,332 nodes, 377,588 edges) and a 9,745-node part of it; noise by rewiring
edges; 10 noisy copies per level.

**Results, with their conditions.** Twitter 90,332 nodes, 16 seeds, 20% noise: the
community-blind method maps almost nobody and reduces anonymity by 0 bits; the community-aware
one maps about 40% and reduces it by about 10 bits (16.46 → 6.75). With 4 seeds (10% noise):
77% vs. about 7% re-identified (§7, Fig. 3b text). With partly different user bases (Fig. 4),
the community-aware method still works up to 30% noise.

**Limits.** Simulated noise on one graph, not two real platforms; Infomap only; the attacker has
the identified reference graph. The attack still ends at node level on a node-level target; it
does not attack a released community graph alone.

**Takeaways for Everygraph.**
- **The attacker's intermediate object is exactly a summary map's connections matrix**: a
  weighted graph of communities. So an outsider who holds an identified graph of the same
  population (a crawl, another platform) can run community detection, build the same kind of
  coarse graph, and align it to a shared summary map. Result: regions get real-world names
  ("region #3 is this school/this party"), and every exact count about the region becomes a
  fact about a named group. k-thresholds do not prevent this; it is group-level, not
  individual, disclosure.
- Where: the threat-model paragraph of m5-15 and the docs for `reveal="summary"`; the claim
  must say "does not hide which real group a region is".
- Cheapest falsifiable test (an experiment, not a gate): split lj into two noisy copies,
  build a summary map from one and a Leiden coarse graph from the other, align with weighted
  propagation, count correctly matched top-level regions.

**Safe claims and do-not-claim.** Safe: "community structure helps attackers align graphs; a
weighted graph of communities can be matched across data sets". Do not claim a summary map lets
an attacker re-identify individuals; this paper does not show that.

**Citation leads.** Fu et al. 2017 (arXiv 1703.09028, community-aware de-anonymization
theory); Nilizadeh PhD thesis ch. 4; Korula & Lattanzi and Yartseva & Grossglauser (seed-based theory, via ji-2017-survey).

**Decision proposed.** adopt — as a named threat in m5-15 and in the claim wording.
