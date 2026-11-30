---
id: mcsherry-2005-uniform
title: A Uniform Approach to Accelerated PageRank Computation
authors: Frank McSherry
year: 2005
venue: WWW 2005, 575–582
doi: 10.1145/1060745.1060829
record: crossref:10.1145/1060745.1060829
fulltext: owner download (ACM DL), 2026-11-30
local: /home/tux/graphlab/papers/r2-kernels/2005-mcsherry-uniform.pdf sha256:5ba840fe3ee974492d58821a602200fd3a7222016b49936e5ac6de642e567be5
read: full
read_parts: [§1–4, Appendix A (Theorems 1–2 and proofs), Figs. 1–8]
retrieved: 2026-11-30
area: r2-kernels
cites: [arasu-2002-pagerank, kamvar-2004-adaptive, kamvar-2003-extrapolation]
cited_by: [vandierendonck-2020-graptor]
---
**Problem and contract.** PageRank as x = Ax + d, solved by pushing residuals: keep
y = Ax − x + d; any update z with each z_u between 0 and y_u reduces ‖y‖₁ by at least
Σ r_u|z_u| (Theorem 2), and ‖Px − x‖₁ ≤ 2‖y‖₁ (Theorem 1). The schedule of updates is
free; the limit is the same.

**How it works.** Choices of z: sequential updates (Gauss–Seidel by source, pushing
along out-edges in file order); reiteration inside host groups before moving on;
selective updates (push only u with |r_u y_u|/deg_u above the average); incremental
restart after edge changes via y_B = y_A + (B − A)x; asynchronous distributed pushes.

**Results, with their conditions.** One machine, 2002 crawl of 34 M pages and about
800 M edges, ordered by host then crawl order; cost counted in edge passes, not time.
Sequential updates: about 2× fewer passes than power iteration in crawl order, 3× in
reverse crawl order (80% of edges point backwards in crawl order) (Fig. 1). Host-group
reiteration 2× and 3× gives a further 2× and 3× in passes; measured time for 2× and 3×
reiteration was about 1.25× and 1.5× of one pass (§3.2). Selective updates and the
incremental case gain more in passes (Figs. 5–8).

**Limits.** Single-threaded, sequential order; time barely measured; one web graph with
a host structure.

**Takeaways for Everygraph.** Confirms T10 and its condition: a fixed-order Gauss–Seidel
sweep gains about 2× in passes, and block reiteration gains only where blocks hold most
edges (hosts in web graphs; our count shows social graphs in input order keep 0.35% of
entries inside 65,536-node blocks, `counts/gs-count.md`). The residual-push form is the
basis of delta PageRank in r9-dynamic (incremental restart); no new r2 takeaway.

**Safe claims and do-not-claim.** Safe: "sequential (Gauss–Seidel-like) residual
updates needed about 2–3× fewer edge passes than power iteration on a host-ordered web
crawl (McSherry 2005, Fig. 1)." Do not claim a time gain for parallel or social graphs.

**Citation leads.** Arasu et al. 2002; Kamvar et al. (block structure, adaptive);
Chien et al. (link evolution); later delta-PageRank systems (Maiter, GraphBolt).

**Decision proposed.** none (supports T10; route the incremental part to r9).
