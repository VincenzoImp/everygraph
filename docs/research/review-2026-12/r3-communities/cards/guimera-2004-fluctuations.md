---
id: guimera-2004-fluctuations
title: Modularity from fluctuations in random graphs and complex networks
authors: Roger Guimerà, Marta Sales-Pardo, Luís A. Nunes Amaral
year: 2004
venue: Physical Review E 70, 025101(R)
doi: 10.1103/PhysRevE.70.025101
arxiv: cond-mat/0403660
record: openalex W2111642621 (arXiv cond-mat/0403660)
fulltext: https://arxiv.org/pdf/cond-mat/0403660
local: /home/tux/graphlab/papers/r3-communities/2004-guimera-fluctuations.pdf sha256:e449e76db345cbcfcba2610ea1c44140aaf3d9adb067c4a0e4938d22bc7acc95
code: none
read: full
read_parts: [whole letter: Eq. 1–21, Figs. 1–2, note [20]]
retrieved: 2026-11-30
cites: []
cited_by: [zhang-2014-significant]
area: r3-communities
---
**Problem and contract.** How much modularity does a graph with no community structure
reach, only from fluctuations?

**How it works.** Analytic treatment for Erdős–Rényi graphs checked by simulated annealing.
Eq. 19 (ansatz): M_ER(S, p) = (1 − 2/√S) · (2/(pS))^(2/3), where S is the node count and
pS the mean degree. Scale-free (preferential attachment) graphs also reach finite
modularity; no closed form beyond m = 1 (Eq. 20–21).

**Results, with their conditions.** Fig. 1: Eq. 19 agrees with annealing values for
2/S < p ≪ 1. Arithmetic from Eq. 19 (ours): mean degree 55 (Friendster) gives about 0.11;
mean degree 4 gives about 0.63; mean degree 10 gives about 0.34.

**Limits.** ER graphs; real graphs have skewed degrees and clustering, which raise the
null value. The annealing optimum is higher than what Leiden finds on the same graph,
so the bound is a reference, not a test statistic.

**Takeaways for Everygraph.** A free, closed-form flag for a map region: if the modularity
of a region's split (with the region's own degrees) is not clearly above M_ER at the
region's internal mean degree, the split may be noise. Most at risk: deep regions with
small internal mean degree. Where: m4-07 (tile labels "subdivision"), m4-05. Cost: none.
Calibrate with one rewired-copy Leiden run per region on a sample (`synthesis.md` § 4).

**Safe claims and do-not-claim.** Safe: "sparse random graphs have high maximum
modularity; at mean degree 4 about 0.6 (Eq. 19)". Do not use Eq. 19 as a p-value.

**Citation leads.** Reichardt and Bornholdt 2006 "When are networks truly modular?";
McDiarmid and Skerman (modularity of random graphs, 2018–2020).

**Decision proposed.** adopt as a cheap flag; experiment for calibration.

**Full read (round 2, 2026-11-30).** Whole letter read. Eq. 19 is an ansatz, M_ER(S, p) = (1 − 2/√S)(2/(pS))^(2/3), checked
against simulated annealing only for S ≤ 200 (Fig. 1a); the large-S curve (Fig. 1b,
S ≤ 20,000) comes from the counting argument Eq. 9–16, not from optimization. Two points
the synthesis did not use: (1) **low-dimensional lattices are highly modular with no
fluctuation at all** (Eq. 4–6: M_1D = 1 − 2/√S; M_dD → 1 as S grows), and the authors use
the road network of Europe as their example. So on road graphs a high Q says nothing
about communities beyond geometry, and an ER bound cannot flag that; only a spatial or
lattice null could. (2) For growing scale-free (BA) graphs the modularity is
a + (1 − a)/m times (1 − 2/√S) with a = 0.165 (Eq. 21, S ≤ 400), so the ER bound at
the same mean degree under-estimates the null for skewed graphs, as the synthesis's
failure-mode note already says.
