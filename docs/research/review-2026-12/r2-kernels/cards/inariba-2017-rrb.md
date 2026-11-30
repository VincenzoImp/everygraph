---
id: inariba-2017-rrb
title: Random-Radius Ball Method for Estimating Closeness Centrality
authors: Wataru Inariba, Takuya Akiba, Yuichi Yoshida
year: 2017
venue: AAAI 2017, 125–131
doi: 10.1609/aaai.v31i1.10498
record: crossref:10.1609/aaai.v31i1.10498
fulltext: owner download (AAAI OJS), 2026-11-30
local: /home/tux/graphlab/papers/r2-kernels/2017-inariba-rrb.pdf sha256:80e7b02df865aaec52f91c8f28e857e42f9db93100b76934382f3c1b5a27ce47
read: full
read_parts: [all sections, Algs. 1–2, Theorems 1–11 (proof of 11 omitted by the authors), Tables 1–3, Figs. 1–2]
retrieved: 2026-11-30
area: r2-kernels
cites: [boldi-2013-hyperball, cohen-2014-ads-hip]
cited_by: []
---
**Problem and contract.** Estimate, for every vertex v, the generalized closeness
C_α(v) = Σ_{u≠v} α(d(u, v)) for a decreasing α; α(x) = 1/x is harmonic centrality.
Unweighted graphs, directed or not. The estimate is **unbiased** with a **proven
per-vertex error bound**.

**How it works.** Alg. 1 (RRB): each vertex u draws a rank r_u uniform in [0, 1]; a BFS
from u to depth τ = α⁻¹(r_u / t) increments an integer counter c(v) at every vertex it
visits; the estimate is c(v)/t. So u is counted at v with probability t·α(d(u, v)). For
harmonic centrality τ = ⌊t / r_u⌋: most BFSs are tiny, a few reach the whole graph.
Alg. 2 (RRB-BS) picks t without knowing C: start at t₀ = α(1)·k*/n, double t and
rerun until k̂ = Σc/n ≥ k* + s√k*. The "permutation rank" variant draws ranks as a random
permutation of (2i−1)/2n (better in practice, no proof). Space: one counter per vertex
(O(n log n) bits) plus BFS state.

**Results, with their conditions.**
- Theory: unbiased (Prop. 3); σ(Ĉ(v)) ≤ √(C(v)/t) (Thm. 4); for vertices at or above the
  average centrality, relative RMSE ≤ 1/√k* with probability ≥ 1 − 4/k* − 1/s² over the
  bootstrap (Thm. 9); expected time O(K·k*·m) when max C ≤ K·average C (Cor. 2, Thm. 10);
  the proportional-to-α sampling is optimal among β-RRB methods (Thm. 11, proof omitted).
- Experiments: 2 × Xeon E5540 (2009), **single thread**, C++ for RRB and ADS, the
  authors' **Java WebGraph** HyperBall. Harmonic centrality. Fig. 1: RRB-BS beats
  HyperBall and ADS in RMSE against time on the four smallest graphs (Wiki-Vote to
  web-NotreDame, ≤ 1.5 M edges); "about 20× faster at the same accuracy" on email-Enron.
  Table 3 (k* = 100, permutation ranks): enwiki-2013 (4.2 M nodes, 101 M edges) 224 s,
  soc-LiveJournal1 278 s; mean normalized RMSE over above-average vertices 1.7–5.8% on 12
  graphs, all under the 10% bound. Fig. 2: the measured RMSE lies on the Thm. 4 curve.

**Limits.** Authors: unweighted only in the analysis. Ours:
- **"Unbiased (as opposed to HyperBall)" is an assertion, not a measurement.** The paper
  gives no figure or number for HyperBall's bias; it compares RMSE (bias and variance
  together) averaged over all vertices.
- The comparison with HyperBall uses only graphs up to 1.5 M edges, one thread, and Java
  against C++.
- Each BFS is random access; there is no streamed form. Cost grows with the centrality of
  high-degree vertices (the factor K), which is larger on skewed graphs.
- A parallel form (many small BFSs at once) needs per-thread visited state; the paper has
  none.

**Takeaways for Everygraph.**
- **For #52 (m3-09) this is a better default than HyperBall for harmonic and closeness
  in RAM.** It prints a true guarantee where #52 today must print "no proven bound":
  relative RMSE ≤ 1/√k* for vertices at or above the average, with the stated
  probability. That fits the approximate-results contract directly (guarantee kind,
  k*, s, seed).
- **Bit identity is structural.** Counters are integers and each BFS adds 1 to each
  visited vertex, so the sum does not depend on thread order or chunking. Ranks come
  from the counter RNG keyed by (seed, u) (m2-27); τ = ⌊t/r_u⌋ is one IEEE division,
  correctly rounded on every platform, so no libm. The bootstrap's stop test is
  data-defined. None of HyperBall's four determinism rules is needed.
- **HyperBall stays** for the neighbourhood function, reachable-set sizes, diameter
  estimates and the streamed regime (one sequential pass per hop); RRB cannot stream.
- Costs and risks: about 100–300 edge passes of random-access BFS at k* = 100 (estimate
  from Thm. 1 and the K factor), against HyperBall's diameter-many passes with
  register merges. Per-thread visited sets cost n bits per thread for the few large
  BFSs; small balls fit in a small hash set. No code licence (paper only).
- Cheapest falsifiable test (part of #52's experiment): on soc-Slashdot0902,
  web-NotreDame and com-dblp, compute exact harmonic centrality, then 100 seeds each of
  HyperBall (m = 64) and RRB-BS (k* = 100) at 16 threads. Measure HyperBall's mean
  signed error per vertex (its bias, which nobody has published) and both methods'
  RMSE at equal time. Keep RRB as default if its RMSE at equal time is not worse.

**Safe claims and do-not-claim.** Safe: "RRB's harmonic-centrality estimate is unbiased
and its relative RMSE for above-average vertices is at most 1/√k* (Inariba et al. 2017,
Prop. 3, Thm. 9)." Do not claim "HyperBall is biased" on this source's authority, nor
"RRB is 20× faster than HyperBall" beyond email-Enron on one thread.

**Citation leads.** Akiba–Yano, compact ADS (KDD'16); Cohen 2015 HIP; Chechik, Cohen,
Kaplan, closeness with sampling (APPROX'15); Bergamini et al., top-k closeness; forward
citers of RRB (Semantic Scholar) for parallel versions.

**Decision proposed.** experiment, then adopt for #52 as the in-RAM default for harmonic
and closeness, with HyperBall kept for the other outputs and the streamed regime.
