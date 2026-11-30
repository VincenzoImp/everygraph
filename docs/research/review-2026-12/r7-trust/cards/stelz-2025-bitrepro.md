---
id: stelz-2025-bitrepro
title: Bit-Reproducible Phylogenetic Tree Inference under Varying Core-Counts via Reproducible Parallel Reduction Operators
authors: Christoph Stelz, Lukas Hübner, Alexandros Stamatakis
year: 2025
venue: bioRxiv preprint 2025 (published as "Bit-reproducible parallel phylogenetic tree inference", Bioinformatics 2026, DOI 10.1093/bioinformatics/btag044)
doi: 10.1101/2025.06.02.656320
record: crossref:10.1093/bioinformatics/btag044; biorxiv api 10.1101/2025.06.02.656320 v1
fulltext: https://www.biorxiv.org/content/10.1101/2025.06.02.656320v1.full.pdf (preprint; the journal PDF answered with an HTML page)
local: /home/tux/graphlab/papers/r7-trust/2025-stelz-bitrepro-phylo.pdf sha256:ab497757ce23212e25386ac49842bd5d945129b47cb5cddd1bb569d8ad74b1f7
code: https://doi.org/10.5281/zenodo.15004918 (ReproRed, LGPL); https://doi.org/10.5281/zenodo.15017407 (RAxML-NG variant, GPL) — not read
read: partial
read_parts: [abstract, §1, §2 (ReproRed: fixed reduction tree decoupled from communication, Fig. 2–3), §4 results summary (divergence study, Fig. 4–5; slowdown)]
retrieved: 2026-11-30
area: r7-trust
cites: [ahrens-2020-binned, demmel-2015-reproducible]
cited_by: []
---
**Problem and contract.** Does the core count change the *high-level* result of a
heuristic search whose objective is a parallel float sum? And what does it cost to make
the result bit-identical for any core count?

**How it works.** ReproRed: the reduction follows a fixed binary tree over the ordered
elements, independent of which process holds which elements; each process reduces its
local subtrees and sends partial results along the fixed tree (Fig. 2–3). Applies to any
associative operation, not only sums.

**Results, with their conditions.** RAxML-NG on 10,130 empirical datasets, run at
different core counts: tree searches diverged on over 31% of datasets; 8% of the diverging
ones gave trees significantly worse than the best known (AU test, p < 0.05) (abstract,
Fig. 4–5). Bit-reproducible RAxML-NG: slowdown 0–12.7%, median 0.8%, up to 768 cores
(SuperMUC-NG). ReproRed all-reduce of 4.1×10^6 operands on 48–768 cores: 19.7–48.6 µs,
13–93% slower than a non-reproducible all-reduce; faster than ReproBLAS beyond 10,000
elements per core.

**Limits.** Distributed memory (MPI), one application; the divergence numbers are for
phylogenetics, whose searches are long and greedy.

**Takeaways for Everygraph.**
1. **Independent evidence that determinism changes answers, not only bits**: in a greedy
   heuristic search driven by float sums, the core count alone changed the final answer on
   31% of datasets, sometimes for the worse. Leiden and LPA are greedy searches of the same
   kind; this supports ADR 0014's default for community detection with evidence from
   outside graph work.
2. **The cheap mechanism is a fixed tree decoupled from the schedule** — what our reduction
   blocks of node ranges already do (ADR 0014 Consequences). The 0.8% median slowdown is
   the price there; our expensive part is Leiden's synchronous sub-rounds, not sums.
Licence: code is LGPL/GPL — read only, never copy.

**Safe claims and do-not-claim.** Safe: "in maximum-likelihood phylogenetics, varying the
core count made 31% of tree searches diverge; making the sums bit-reproducible cost a
median 0.8%." Do not transfer the 31% to Leiden; it is a different search.

**Citation leads.** Hübner & Stamatakis on reproducibility of RAxML; ReproBLAS; Villa et al.
2009 (non-associativity on multithreaded systems); Shanmugavelu et al. 2024.

**Decision proposed.** adopt as evidence for D14 (cite in ADR 0014's context); no code change.
