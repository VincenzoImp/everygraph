---
id: krause-2025-detjet
title: Deterministic Parallel High-Quality Hypergraph Partitioning
authors: Robert Krause, Lars Gottesbüren, Nikolai Maas
year: 2025
venue: arXiv (ALENEX-style engineering paper)
arxiv: 2504.12013
fulltext: https://arxiv.org/abs/2504.12013
local: /home/tux/graphlab/sota-2026-11-26/papers/communities/2025-krause-det-mtkahypar.pdf sha256:dfc1e18f636396b04297a8787d036aefc55fc9d9e0eac3ae1066e557e942c538
code: https://github.com/kahypar/mt-kahypar (presets since v1.5.2; not read here)
read: full
read_parts: [whole body: §1–§8, Algorithms 1–4, Table 1, Figs. 1–12, Appendices A–C]
retrieved: 2026-11-30
record: openalex W4416542748
cites: [gottesburen-2022-detmtkahypar]
cited_by: [gilbert-2026-pleiden]
area: r3-communities
---
**Problem and contract.** Close the quality gap of deterministic Mt-KaHyPar (Jet
refinement made deterministic; better deterministic coarsening).

**How it works.** (i) Jet's afterburner: a synchronous filter that recomputes each
candidate's gain as if higher-priority candidates had moved. (ii) Prefix doubling (§6):
100 sub-rounds of one vertex each (sequential), then each sub-round doubles in size up to
1% of the vertices, so early decisions see clusters that already formed. (iii) Swap
prevention (§6): pairs with T[u] = v and T[v] = u are found before the commit and one of
them stays.

**Results, with their conditions.** §7.2: the old deterministic coarsening was 1.5%
below non-deterministic in the geometric mean (0.6% on graphs); bug fix + swap
prevention + prefix doubling close the gap; prefix doubling improves initial partitions,
not final ones; deterministic coarsening 16% (old) and 24% (new) slower than
non-deterministic (EPYC 9684X, 64 cores, their set).

**Limits.** Partitioning, hypergraphs; refinement downstream compensates bad coarsening,
which Leiden's level 0 does not have.

**Takeaways for Everygraph.**
- Swap prevention is the cheap generalization of our singleton smaller-label rule; it
  matters more if sub-rounds become block-granular (more neighbours decide together).
  Where: m4-12 S8; the I/O design (`synthesis.md` § 2). Cost: one pass over the sub-round's
  targets. Test: E1 with and without it.
- Prefix doubling adds barriers and many tiny serial sub-rounds; out of core each tiny
  sub-round is a dependent read. It conflicts with block-granular I/O unless the tiny
  sub-rounds are blocks too.

**Safe claims and do-not-claim.** Safe: "swap prevention and a bug fix closed a 1.5% deterministic coarsening gap; prefix doubling improved only initial partitions (§7.2)". Do not claim the gains for modularity or Leiden.

**Citation leads.** Jet (GPU, Gilbert et al.); Mt-KaHyPar releases v1.5.2–v1.6 changelogs; Appendix B ablation.

**Decision proposed.** experiment (swap prevention together with E1); defer prefix doubling.

**Full read (round 2, 2026-11-30).** Whole body read, with Appendices A–C. Three facts change how this work is cited.
(1) **The 1.15× is not a price of determinism.** §7.5 compares DetJet (deterministic,
Jet refinement) with Mt-KaHyPar-Default (non-deterministic, parallel FM refinement):
two different refinement algorithms. The like-for-like numbers are in §7.2: the
deterministic coarsening (a synchronous clustering by local moving, the part closest to
Leiden's local moving) is 1.16× (old schedule) and 1.24× (prefix doubling) the time of
non-deterministic coarsening, 64 cores. Mt-KaHyPar-SDet (all phases synchronous label
propagation) is about 2× faster than DetJet, not slower.
(2) **Their sub-round count is not small.** Prefix doubling runs 100 one-vertex
sub-rounds, then doubles each sub-round up to 1% of the vertices; the rest takes about
100 more sub-rounds of 1%. That is about 200 sub-rounds per coarsening pass, more than
our 64–128 on lj and orkut. Few sub-rounds (r = 3) was the 2022 setting.
(3) Refinement dominates DetJet's time on large instances (Fig. 12), so the 1.15× is
diluted by the phase that is not local moving.
Other details: tie-breaks and selection by sort, prefix sum and binary search;
deterministic flows from the uniqueness of inclusion-minimal and -maximal min cuts
(Picard–Queyranne), with a non-deterministic flow solver; a subtle termination-check bug
that broke determinism. Instances include livejournal, orkut, twitter-2010, friendster.
