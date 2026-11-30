---
id: kamvar-2003-extrapolation
title: Extrapolation Methods for Accelerating PageRank Computations
authors: Sepandar D. Kamvar, Taher H. Haveliwala, Christopher D. Manning, Gene H. Golub
year: 2003
venue: WWW 2003
doi: 10.1145/775152.775190
record: crossref:10.1145/775152.775190
fulltext: https://web.archive.org/web/2020id_/https://nlp.stanford.edu/pubs/extrapolation.pdf (author page archived; the host refuses connections from this machine)
local: /home/tux/graphlab/papers/r2-kernels/2003-kamvar-extrapolation.pdf sha256:3ebb99abb0ef0d7100e42eecd133acf4edeed3df9d0f3980d4189d31df518c5a
code: none
read: partial
read_parts: [§3, §5, §6, figure captions] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: []
---
**Problem and contract.** Fewer power iterations for PageRank by extrapolating the iterates.

**How it works.** Aitken: componentwise Δ² on three iterates. Quadratic extrapolation: assume the iterate is a combination of three eigenvectors and subtract the estimates of the second and third, from four iterates and a small least-squares solve; applied periodically.

**Results, with their conditions.** LargeWeb (80 M nodes, about 1 B links), one Athlon 1.5 GHz, L1 residual. Quadratic extrapolation saves 23% of wall time at c = 0.90 to 1e-3 (Fig. 3), 31% at 0.95 (Fig. 4), 69% at 0.99 to 1e-2 (Fig. 5). No result at c = 0.85; Golub and Greif (2006) state there is no gain at 0.85.

**Limits.** 3–4 extra vectors of n; residual spikes; Aitken may not converge if applied too often.

**Takeaways for Everygraph.** Deterministic with fixed-order dot products and the same fixed point, but the gain at damping 0.85 (our default and LDBC's) is unproven and likely small (inference).

**Safe claims and do-not-claim.** Safe: "Quadratic extrapolation saved 23–69% of time at damping 0.90–0.99 on an 80 M-node web graph." Do not claim any gain at 0.85.

**Citation leads.** Golub–Greif 2006 (golub-2006-arnoldi); McSherry WWW'05 (ACM, missing); Brezinski–Redivo-Zaglia vector extrapolation.

**Decision proposed.** reject at damping 0.85; monitor if damping ≥ 0.95 becomes a use case.
