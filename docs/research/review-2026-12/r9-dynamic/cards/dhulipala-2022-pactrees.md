---
id: dhulipala-2022-pactrees
title: "PaC-trees: supporting parallel and compressed purely-functional collections"
authors: Laxman Dhulipala, Guy E. Blelloch, Yan Gu, Yihan Sun
year: 2022
venue: PLDI 2022
doi: 10.1145/3519939.3523733
arxiv: 2204.06077
record: crossref:10.1145/3519939.3523733; arxiv:2204.06077
fulltext: https://arxiv.org/abs/2204.06077
local: /home/tux/graphlab/papers/dynamic/2022-dhulipala-pac-trees.pdf sha256:6f469e90b12c8986b86c4fe70b2ec54688bb925c4cf832784e700a613fff6820
code: https://github.com/ParAlg/CPAM [MIT, checked through the GitHub API] (not cloned)
read: partial
read_parts: [abstract, §4 blocked-leaf definition and space bound, §7 batch bound, §10.5 graphs, Table 4, Fig. 11 text]
retrieved: 2026-11-30
area: r9-dynamic
cites: [dhulipala-2019-aspen]
cited_by: []
---
**Problem and contract.** Purely functional ordered sets and maps with leaves blocked
into arrays of B to 2B entries, optionally difference-encoded, with parallel batch
operations. Used for streaming graphs as a two-level tree.

**How it works.** A join-based balanced tree whose leaves are compressed blocks (§4).
The space bound on blocks is deterministic, unlike the expectation-only bound of C-trees
(§4, after Theorem 4.2). Batch insert or delete of m elements has the bounds of §7.

**Results, with their conditions.** Memory in GiB (Table 4): Friendster (65.6 M nodes,
3.61 B entries) 14.6 vs Aspen 19.1 (1.30×); Twitter 7.59 vs 9.42. That is about 34.7
bits per entry on Friendster (arithmetic: 14.6 GiB × 8 × 2^30 / 3.61 × 10^9). GBBS's
static difference-encoded arrays are the baseline in Fig. 11; PaC-trees are 1.3–2.6×
smaller than Aspen (§10.5).

**Limits.** "Deterministic chunking" here means a deterministic bound, not a layout that
is independent of the update history: block boundaries depend on the sequence of
joins and splits. The earlier review (sota-dynamic § 0.3 A3) said PaC-trees "chose
deterministic chunking for the same reason" as A3; that reading overstates the paper.
In memory only.

**Takeaways for Everygraph.**
- Even the best functional compressed store costs about 1.5× Everygraph's bits on
  Friendster (34.7 vs 23.2 bits per entry). Static runs remain the cheaper read path.
- Correction for the record: history independence is not a property PaC-trees claim.
  A3 stands on Everygraph's own encoder (a pure function of the lists), not on PaC-trees.

**Safe claims and do-not-claim.** Safe: "PaC-trees store Friendster in 14.6 GiB, 1.3×
less than Aspen (Table 4)." Do not claim that PaC-tree layouts are history independent.

**Citation leads.** CPAM code; "deterministic sampling" references; join-based trees
(Blelloch, Ferizovic, Sun).

**Decision proposed.** reject as a store; monitor.
