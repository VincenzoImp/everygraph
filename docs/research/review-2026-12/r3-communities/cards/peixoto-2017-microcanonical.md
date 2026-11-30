---
id: peixoto-2017-microcanonical
title: Nonparametric Bayesian inference of the microcanonical stochastic block model
authors: Tiago P. Peixoto
year: 2017
venue: Physical Review E 95, 012317
doi: 10.1103/PhysRevE.95.012317
arxiv: 1610.02703
record: openalex W2531871281
fulltext: https://arxiv.org/pdf/1610.02703
local: /home/tux/graphlab/papers/r3-communities/2017-peixoto-microcanonical.pdf sha256:3302990bcb6f7b78081647e96fb5ca1b799ccfac9f15a0b62e80932d81f961f9
code: graph-tool (LGPL-3.0; not read); closed-form use in clust-libreville-rs `src/assess.rs`
read: partial
read_parts: [abstract, §I, §II (Eq. 13 description length, Eq. 17, 19, 21 priors), §II.D nested SBM hierarchies (start)]
retrieved: 2026-11-30
cites: [peixoto-2014-nestedsbm]
cited_by: [clustlibreville-2026]
area: r3-communities
---
**Problem and contract.** Infer the number of groups and their hierarchy without
overfitting, with a microcanonical SBM and nested priors.

**How it works.** The description length Σ = −log P(A | k, e, b) − log P(k | e, b) − log
P(e) − log P(b) (Eq. 13 and the priors of Eq. 17–21) charges both the data given the
partition and the partition itself. The nested SBM puts a prior on the block edge counts
e that is itself an SBM, level by level (§II.D): a level is kept only when it shortens Σ.

**Results, with their conditions.** Inference by MCMC; not re-checked here (the earlier
review quotes "up to 10^7 edges on a laptop" from peixoto-2021-descriptive).

**Limits.** Fitting is costly; **scoring a given partition is not**: Σ needs only the
degrees, the block sizes and the block edge-count matrix.

**Takeaways for Everygraph.** Scoring each stored hierarchy level by Σ (uniform-prior form,
as clust-libreville-rs does) is O(quotient entries) and gives the Q3 test "does this level
shorten the description?" (synthesis § 4, item 0; T12). Not a fit: our levels come from
Leiden, so a level that fails the test is reported as weakly supported, not replaced.
Where: m4-07, m4-16. Test: E5.

**Safe claims and do-not-claim.** Safe: "the description length of a fixed partition is a
closed form of degrees, sizes and block edge counts (Eq. 13 and priors)". Do not claim
our Leiden levels are SBM inferences.

**Citation leads.** Peixoto 2014 (nested SBM, carded); Karrer–Newman 2011 (DC-SBM, queue);
Peixoto "Bayesian stochastic blockmodeling" (2019 chapter).

**Decision proposed.** experiment (score levels in E5).
