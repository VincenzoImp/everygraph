---
id: cordasco-2011-semisync
title: Community Detection via Semi-Synchronous Label Propagation Algorithms
authors: Gennaro Cordasco, Luisa Gargano
year: 2011
venue: IEEE BASNA 2010 (arXiv 2011)
arxiv: 1103.4550
record: arXiv 1103.4550
fulltext: https://arxiv.org/pdf/1103.4550
local: /home/tux/graphlab/papers/r3-communities/2011-cordasco-semisync.pdf sha256:6524511e02bc8baf465e36fe572ec82d60964608e5b3ee85dc01a36202ac690b
code: none
read: full
read_parts: [whole paper: §I–§VII, Algorithms 1–3, Theorem 1, Table I, Figs. 1–6]
retrieved: 2026-11-30
cites: []
cited_by: []
area: r3-communities
---
**Problem and contract.** Synchronous LPA oscillates; asynchronous LPA is hard to
parallelize and unstable. A semi-synchronous LPA should do both.

**How it works.** Colour the graph; within a propagation step, colour classes run one after
another (each class synchronously, since it is an independent set), each reading the
labels already updated by earlier classes (Algorithm 3). Theorem 1: with stop criterion
(c1) it converges whatever the tie rule; the proof counts monochromatic edges, which no
step can decrease because adjacent vertices never update together.

**Results, with their conditions.** Seven small real networks (≤ 40 K nodes); quality
comparable to asynchronous LPA.

**Limits.** Small graphs; colouring-based, so its stages scatter in storage.

**Takeaways for Everygraph.** The convergence argument says what option B (synchronous
blocks, sequential inside a block) keeps and loses: inside a block, sequential moves keep
the potential argument; across blocks of one sub-round, adjacent nodes may still move
together, so oscillation stays possible on cross-block edges, as today. Hence swap
prevention on cross-block pairs (krause-2025-detjet). Where: synthesis § 2.

**Safe claims and do-not-claim.** Safe: "semi-synchronous LPA converges because adjacent
vertices never update together (Theorem 1)". Do not claim the theorem covers modularity
local moving or block schedules.

**Citation leads.** Its citers on parallel LPA; Leung et al. 2009 (LM09); Raghavan 2007.

**Decision proposed.** adopt as rationale for swap prevention in option B.

**Full read (round 2, 2026-11-30).** Whole paper read. Confirms the card: convergence (Theorem 1) needs that no two adjacent
vertices update together, which a proper colouring gives; the potential is the count of
monochromatic edges. Synchronous LPA-Max oscillates with period at most 2 (Poljak–Sura),
which is the case swap prevention removes. Experiments are on 7 graphs of at most 31,163
vertices, 100 runs each: semi-synchronous modularity is within the asynchronous spread,
with lower standard deviation. Nothing at our scale.
