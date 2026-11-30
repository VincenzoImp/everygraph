---
id: backstrom-2007-wherefore
title: "Wherefore art thou R3579X? Anonymized social networks, hidden patterns, and structural steganography"
authors: Lars Backstrom, Cynthia Dwork, Jon Kleinberg
year: 2007
venue: WWW 2007
doi: 10.1145/1242572.1242598
record: openalex:W2163263459
fulltext: https://www.cs.cornell.edu/home/kleinber/www07-anon.pdf (author page)
local: /home/tux/graphlab/papers/r10-users/2007-backstrom-wherefore.pdf sha256:df7b36d99ce0ebb2bb91817eebdbb1cf5767b755ad19ceefbe6bb3d2a1932d36
read: full
read_parts: [§1–5, Thm 2.1, Thm 3.1, Fig. 1–3]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [hay-2008-resisting, narayanan-2009-deanonymizing, ji-2017-survey, liu-2008-identity]
---
**Problem and contract.** Can one anonymized copy of a social graph (names replaced by random
ids, no attributes, undirected) reveal whether edges exist between chosen people? Adversary
either joins the network before release (active), or is an ordinary member who colludes with a
few friends after release (passive).

**How it works.** Walk-based active attack: create k fake accounts with a random internal graph
plus a Hamiltonian path and random external degrees, link subsets of them to each target, then
find the planted subgraph after release by a search pruned by degree and internal-edge tests
(§2). Cut-based attack: attach a dense random subgraph by few edges and find it with a
Gomory–Hu tree (§3). Passive attack: a user and k−1 neighbours search for their own known
subgraph and the neighbours attached to unique subsets of them (§4).

**Results, with their conditions.** On LiveJournal (crawl of Feb 2006; 4.4 M nodes, 77 M edges in
the giant component, §2.3): k = 7 fake nodes find the planted subgraph with high probability
(Fig. 1, two degree ranges [10,20] and [20,60]) and reveal on average 34 and 70 targets, i.e.
up to C(70,2) = 2,415 edge relations. The search tree stays near the count of nodes with the
first degree (~90,000 vs ~70,000). Every Hamiltonian 7-node graph already occurs in LiveJournal,
so uniqueness comes from the degree sequence. Theory: Θ(log n) nodes suffice (Thm 2.1);
Ω(√log n) are necessary; the cut-based attack meets this. Cut-based numbers: on 100 M nodes,
12 fake accounts identify 3 users with probability ≥ 0.99 (§3). Passive: coalitions of 4 (refined
algorithm) find themselves with high probability (Fig. 2); a coalition of k can compromise at
most 2^k − 1 users and in practice few (Fig. 3); a semi-passive variant compromises many more.

**Limits.** LiveJournal is public data with anonymization simulated. The authors do not attack
any aggregated release. Active attacks need the ability to create accounts and edges before
release; that does not apply to most graphs a user loads into Everygraph, but it applies to any
graph scraped from an open platform. §5 argues that fixing particular attacks misses the point
and points to differential privacy and to interactive mechanisms; it states that too many
accurate answers lead to "blatant non-privacy" (citing Dinur–Nissim).

**Takeaways for Everygraph.**
- Confirms m8-09 and the DECISIONS row "A structure-only export": topology alone identifies
  people, also on lj itself (the same LiveJournal graph family Everygraph benchmarks on). The
  `--topology-only` notice should keep saying so. No code change.
- For a **full** `.egmap` (per-node adjacency, degrees, tree paths) every attack here applies
  unchanged; `reveal="full"` must be described as "everything needed to rebuild the graph".
- For a **summary** map the walk-based search has nothing to search (no node-level records). A
  variant remains possible in principle (my inference, not tested in any paper read): planted
  accounts that form their own region of ≥ k nodes, linked to targets, would shift the pair
  weights between their region and the targets' regions, telling the attacker which region a
  target is in. Region membership is weaker than edge disclosure, but m5-15's threat model should
  name it. Cheapest test: plant 7–20 nodes in lj with the paper's recipe and check what a summary
  map shows.

**Safe claims and do-not-claim.** Safe: "removing names does not protect a graph; a few planted
or colluding accounts suffice on a 4.4 M-node social graph". Do not use it to claim that summary
maps are attackable in the same way; nobody showed that.

**Citation leads.** Dwork et al. on differential privacy (refs. [11, 12]); Dinur–Nissim 2003 (ref. [10]);
Gomory–Hu cut trees on Web graphs (ref. [16]).

**Decision proposed.** adopt (as evidence for wording in m8-09 and for `reveal="full"`).
