---
id: sahu-2024-heuristicleiden
title: "Heuristic-based Dynamic Leiden Algorithm for Efficient Tracking of Communities on Evolving Graphs"
authors: Subhajit Sahu
year: 2024
venue: arXiv preprint
arxiv: 2410.15451
record: arxiv:2410.15451
fulltext: https://arxiv.org/abs/2410.15451
local: /home/tux/graphlab/papers/dynamic/2024-sahu-heuristic-dynamic-leiden.pdf sha256:7c70340a5ac491e1b4b65ee59d3ff5561d6960de26a08e67a1e539815adf93c0
code: none checked
read: partial
read_parts: [abstract, §4 refinement threshold and id tracking, §5 results text incl. membership-match paragraph]
retrieved: 2026-11-30
area: r9-dynamic
cites: [sahu-2024-dfleiden]
cited_by: []
peer_reviewed_version: r3-communities card sahu-2026-tracking (HPDC 2026, read in full 2026-11-30)
---
**Problem and contract.** As `sahu-2024-dfleiden`, plus refining only communities whose
accumulated change exceeds a threshold, and tracking community ids across snapshots.

**How it works.** A per-community cumulative change; refine above τ_re (0.6 suggested,
§4); keep old ids where possible.

**Results, with their conditions.** Mean speedups 3.9×, 4.4× and 6.1× (ND, DS, DF) on
large graphs with random batches (abstract). The decisive measurement for Everygraph:
after deleting a batch and reinserting it, memberships match those of static Leiden on
the identical graph 84% (batch 10^-7 |E|) down to 44% (0.1 |E|) with id tracking, and
"near zero" without (lines 326–331 of our text copy).

**Limits.** Same non-determinism as DF Leiden.

**Takeaways for Everygraph.** *Path dependence is measured*: the same graph reached by
a different history gives a different partition. So an incrementally maintained
partition cannot be cached under the graph identity alone; it must be keyed by the
history (base + ordered batches) or be labelled a different result kind. This is
already in m9-04's text; this card is its primary source.

**Peer-reviewed version.** The HPDC 2026 paper (`sahu-2026-tracking` in r3-communities,
read in full) keeps the same method and the same figures: 84% to 44% match for DF Leiden
with tracking, near zero without (its Fig. 2); mean speed-ups 3.9×, 4.4×, 6.1×. It also
shows the tracking step itself is not deterministic (parallel Boyer–Moore votes, new ids
claimed from random start points with compare-and-swap).

**Safe claims and do-not-claim.** Safe: "After delete-and-reinsert, memberships matched
static Leiden 84% to 44% depending on batch size (Sahu 2024; Sahu, HPDC 2026, Fig. 2)." Do not generalize to
deterministic or synchronous implementations.

**Citation leads.** Community-tracking literature (Greene et al. 2010); r3's
sahu-2026-tracking.

**Decision proposed.** adopt as evidence for history-keyed incremental results.
