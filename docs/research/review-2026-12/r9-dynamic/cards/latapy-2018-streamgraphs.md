---
id: latapy-2018-streamgraphs
title: "Stream Graphs and Link Streams for the Modeling of Interactions over Time"
authors: Matthieu Latapy, Tiphaine Viard, Clémence Magnien
year: 2018
venue: Social Network Analysis and Mining 8(1), 2018
doi: 10.1007/s13278-018-0537-7
arxiv: 1710.04073
record: crossref:10.1007/s13278-018-0537-7; arxiv:1710.04073
fulltext: https://arxiv.org/pdf/1710.04073
local: /home/tux/graphlab/papers/r9-dynamic/2018-latapy-stream-graphs.pdf sha256:250ae1950cf76a734f0b38ef9afd6bc79dcd10498c1378b261b0204ac7b0631c
code: none (the authors' group maintains the "Straph" library; not checked)
read: partial
read_parts: [abstract, §1, §2 notations, §3 stream graphs and link streams, contents of §4–§19 (headings), §19 Δ-analysis and instantaneous links (intro)]
retrieved: 2026-11-30
area: r9-dynamic
cites: [holme-2012-temporal, casteigts-2012-tvg]
cited_by: []
---
**Problem and contract.** A formalism that generalizes graph concepts (density, degree,
paths, components, cliques, clustering, k-cores, centralities) to interactions over
time, consistent with graph theory when time is trivial.

**How it works.** A stream graph S = (T, V, W, E): a time span T, nodes V, node
presence W ⊆ T × V and link presence E ⊆ T × V ⊗ V; a link stream is the case where
every node is present all the time (§3). Sizes are measures over time (lengths of
intervals in continuous time, counts in discrete time, §2). Instantaneous links (zero
duration) are handled by Δ-analysis: each link is taken to last Δ (§19).

**Results, with their conditions.** A formalism; no measurements.

**Limits.** No algorithms at scale; many concepts have no efficient algorithm.

**Takeaways for Everygraph.**
- *Node presence over time* is a distinct concept from link presence. Everygraph's
  window keeps "only nodes that still have an edge" (`design/DECISIONS.md`, "Nodes in a
  view"), i.e. node presence derived from links — the link-stream view. That is a valid,
  standard choice; write it as such in m7-05's design note. No node time column is
  needed for 0.1.
- *Instantaneous events need a Δ* for some measures (temporal degree over a window
  of length Δ): this is m7-05's "time buckets" for aggregates. Consistent; no change.

**Safe claims and do-not-claim.** Safe: "Stream graphs separate node presence from link
presence (Latapy et al. 2018, §3)." Do not claim that the formalism gives efficient
algorithms.

**Citation leads.** Straph library; Viard's temporal cliques; temporal k-cores
(Galimberti span-cores).

**Decision proposed.** monitor; use as vocabulary.
