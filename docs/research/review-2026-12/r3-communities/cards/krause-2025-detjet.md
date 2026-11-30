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
read: partial
read_parts: [§4 afterburner (Algorithm 2), §6 "Prefix Doubling Schedule" and "Preventing Vertex Swaps", §7.2 deterministic coarsening results]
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
