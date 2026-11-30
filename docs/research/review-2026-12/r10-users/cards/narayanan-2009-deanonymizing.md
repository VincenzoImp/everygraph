---
id: narayanan-2009-deanonymizing
title: De-anonymizing social networks
authors: Arvind Narayanan, Vitaly Shmatikov
year: 2009
venue: IEEE Symposium on Security and Privacy 2009, pp. 173–187
doi: 10.1109/SP.2009.22
arxiv: 0903.3276
record: crossref:10.1109/sp.2009.22
fulltext: https://arxiv.org/abs/0903.3276
local: /home/tux/graphlab/papers/human-factors/2009-narayanan-deanonymizing-social-networks.pdf sha256:ba4c7790586c2b1a9f5f8f331ecae246b22d5195516385e70f954aaebfa2a8fe
read: partial
read_parts: [abstract, §1–2, §5.1 seed identification, §6 (6.1, 6.2.1, 6.2.2) results, §7; re-read for this card, earlier review read §6]
retrieved: 2026-11-30
area: r10-users
cites: [backstrom-2007-wherefore]
cited_by: [nilizadeh-2014-community, ji-2017-survey]
---
**Problem and contract.** Passive, large-scale re-identification of an anonymized social graph
using a different, overlapping graph with identities as auxiliary data. No sybils, no
attributes; robust to noise.

**How it works.** Seed identification (find a few k-cliques by degrees and common-neighbour
counts, within a tolerance), then propagation: repeatedly map an unmapped neighbour of mapped
pairs by the share of already-mapped neighbours, with an eccentricity test and reverse checks.

**Results, with their conditions.** Seed identification on LiveJournal (5.3 M nodes, 77 M
edges) works with imprecise auxiliary data (Fig. 1). Propagation on pairs of >100,000-node
subgraphs shows a phase transition in the number of seeds (Figs. 2–3; 25% node overlap, 50% edge
overlap). Main experiment: Flickr (auxiliary) → anonymized Twitter, about 27,000 ground-truth
mappings from usernames/names/locations, 150 random seeds of degree ≥ 80; weighted by
centrality, **30.8% re-identified correctly, 12.1% incorrectly, 57% not identified**; 41% of the
errors (5% overall) land at distance 1 from the true node and 55% (6.7% overall) on a node with
the same reported location, so even errors place a person in the right cluster (§6.2.2).

**Limits.** Ground truth exists only for users with matching names, possibly easier cases (the
authors say so). Seed numbers depend on the graph. Node-level graphs only; no aggregated release
is attacked.

**Takeaways for Everygraph.**
- Supports, unchanged, the DECISIONS rows "A structure-only export" (never "anonymized") and
  "What a shared map reveals" for `reveal="full"`.
- The "wrong node, right cluster" result matters for summaries: group membership is itself a
  disclosure. Combine with nilizadeh-2014-community for the region-level threat.
- The figure 30.8% / 12.1% now cited in m5-15 and m8-09 is correct (§6.2.2). Add "weighted by
  centrality" if the number is quoted precisely.

**Safe claims and do-not-claim.** Safe: as cited in m8-09. Do not use it as evidence against
summary maps directly; it attacks node-level graphs.

**Citation leads.** Nilizadeh et al. 2014 (community boost, carded); Srivatsa & Hicks and Pedarsani &
Grossglauser (both via ji-2017-survey).

**Decision proposed.** adopt (already adopted; wording check only).
