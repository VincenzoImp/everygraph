---
id: liu-2008-identity
title: Towards identity anonymization on graphs (read via the extended chapter "Towards identity anonymization in social networks", Clarkson, Liu, Terzi 2010)
authors: Kun Liu, Evimaria Terzi (chapter adds Kenneth L. Clarkson)
year: 2008
venue: SIGMOD 2008; chapter in Link Mining: Models, Algorithms, and Applications (Springer 2010), pp. 359–385
doi: 10.1145/1376616.1376629   # chapter: 10.1007/978-1-4419-6515-8_14
record: openalex:W1998091733 ; crossref:10.1007/978-1-4419-6515-8_14
fulltext: https://cs-people.bu.edu/evimaria/papers/chapter.pdf (Terzi's page; the chapter, not the SIGMOD paper)
local: /home/tux/graphlab/papers/r10-users/2010-clarkson-identity.pdf sha256:bbdcf620471bff75b47f42588aff4443879b44a88a08c77402b9dd8a0785eb3e
read: partial
read_parts: [chapter §1–3 (definitions, Problems 1–3), DP algorithm, experiments section (datasets, L1 cost, CC, APL), Fig. 3–7 captions; SIGMOD original not read]
retrieved: 2026-11-30
area: r10-users
cites: [backstrom-2007-wherefore, hay-2008-resisting]
cited_by: [hay-2008-resisting, ji-2017-survey, wang-2019-graphprotector]
---
**Problem and contract.** An adversary knows the degree of a target. A graph is k-degree
anonymous if every degree value occurs at least k times. Find the k-degree-anonymous graph
reachable with the fewest edge additions/deletions.

**How it works.** Two steps: (1) a dynamic programme turns the sorted degree sequence into a
k-anonymous one with minimum L1 change, O(n^2), then O(nk) using the fact that no group needs
more than 2k−1 members; (2) build a graph with that sequence close to the original (greedy swap,
supergraph). Data: synthetic random, small-world, scale-free graphs; Enron (151 users), a power
grid, co-authors (7,955 authors).

**Results, with their conditions.** Anonymization cost grows with k and is highest on scale-free
graphs because hub degrees must move a lot (text on Fig. 4a). Clustering coefficient changes
little; the largest gap reported is 0.24 on co-authors at k = 100 with one algorithm. Greedy Swap
changes 0.12 of edges at k = 100 on co-authors (Fig. 7 text).

**Limits.** Protects only against a degree-knowing adversary; Hay et al. and Ji et al. note that
other structure (neighbour degrees, paths, communities) still identifies nodes. Small graphs.
It edits the data, which conflicts with exact output. The SIGMOD paper itself was not read
(listed in missing-privacy.md, low priority).

**Takeaways for Everygraph.**
- Reject as a mechanism: it changes edges, and Everygraph promises exact numbers.
- Keep its threat: **degree is a quasi-identifier, hubs most of all.** In a summary map a small
  region's `volume` is the sum of its members' degrees; if one hub dominates it, `volume` is
  close to the hub's degree (the SDC "dominance" problem, see hundepool-2026-sdchandbook § 4.2.1).
  m5-15 could add a dominance check (largest member degree / region volume above a threshold →
  merge further or round `volume`). Cost: one pass at export. Test: an oracle graph with a star
  inside a k-node region.

**Safe claims and do-not-claim.** Safe: "a node's degree alone can single it out; k-degree
anonymity needs edge edits". Do not cite it as protecting against general structural attacks.

**Citation leads.** Pei & Zhou (neighbourhood anonymity, chapter ref. [18]); Korolova et al. (ref. [13]); Ying & Wu
(ref. [22]); Zheleva & Getoor (ref. [23]).

**Decision proposed.** reject (mechanism); adopt the dominance concern as a test in m5-15.
