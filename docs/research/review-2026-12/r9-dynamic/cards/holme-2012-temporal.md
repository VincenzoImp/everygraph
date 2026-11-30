---
id: holme-2012-temporal
title: "Temporal Networks"
authors: Petter Holme, Jari Saramäki
year: 2012
venue: Physics Reports 519(3)
doi: 10.1016/j.physrep.2012.03.001
arxiv: 1108.1780
record: crossref:10.1016/j.physrep.2012.03.001; arxiv:1108.1780
fulltext: https://arxiv.org/pdf/1108.1780
local: /home/tux/graphlab/papers/r9-dynamic/2012-holme-temporal-networks.pdf sha256:19e62d667ef3dd20c5380a467fc3990d648d94ae5387d94b66e2c2c1977107f2
code: none
read: partial
read_parts: [§I introduction, §II representations (contact sequences, interval graphs, aggregated graph), §III.A time-respecting paths and reachability, §III.B waiting-time limits, list of randomized reference models (§IV.C headings)]
retrieved: 2026-11-30
area: r9-dynamic
cites: []
cited_by: [wu-2014-temporalpaths]
---
**Problem and contract.** A review of networks whose edges are active at given times,
from physics and network science.

**How it works.** Two base representations (§II, Fig. 4): a *contact sequence* — triples
(i, j, t) of negligible duration, equivalently a set of pairs each with a non-empty set
of contact times — and an *interval graph* — pairs with sets of activity intervals
(t, t′). The "aggregated graph" has an edge wherever a pair ever had a contact.
Time-respecting paths (also "journeys", "non-decreasing paths") make reachability
non-transitive and asymmetric (§III.A, Fig. 1); some processes also bound the waiting
time at a node (§III.B). Randomized reference models (shuffled times, randomized
contacts, edge randomization) serve as null models (§IV.C).

**Results, with their conditions.** A review; no new measurements.

**Limits.** Physics-oriented; little on storage or computation at scale.

**Takeaways for Everygraph.**
- *Everygraph's event model is exactly the contact sequence:* ADR 0028's pairs in the
  adjacency with their events (times) beside them is Holme's "set of edges E and, for
  e ∈ E, a non-empty set of times of contacts". The analytic graph of the kernels is the
  aggregated graph. This is evidence that ADR 0028 chose the standard model; no change.
- *Interval graphs are the second standard model* and are not expressible today (a time
  is one instant). Reserve an end-time role beside the time role (same reservation as
  `wu-2014-temporalpaths`), and state that a window over interval edges keeps an edge
  whose interval overlaps the window — a semantic choice to write down when the role is
  added, not now.
- *Waiting-time limits* (Δt) are a parameter of temporal reachability; m7-05's
  definition of time-respecting paths should list it.
- *Temporal null models* (time shuffling) are relevant to honest maps on temporal data
  (r3/r4 scope; pass the lead on).

**Safe claims and do-not-claim.** Safe: "Contact sequences and interval graphs are the
two standard representations of temporal networks (Holme & Saramäki 2012, §II)." Do not
claim the review covers systems or storage.

**Citation leads.** Holme 2015 "Modern temporal network theory: a colloquium" (EPJ B);
Casteigts et al. TVG; Latapy et al. stream graphs; Pan & Saramäki (waiting times);
Kempe, Kleinberg, Kumar (2002).

**Decision proposed.** adopt (vocabulary and model check); reserve the end-time role.
